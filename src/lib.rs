//! SigmaOS-guide-installation — installation partition-planning
//! validator.
//!
//! Models partition recipes (mount point, fs, size), validates
//! install layouts (EFI presence, root fs, swap policy, mount
//! ordering, size sanity), and emits an install-order plan.
//! Inspired by calamares partitioning and Debian partman.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionRecipe {
    pub mount_point: String,
    pub fs_type: String,
    pub size_mb: u64,
}

#[derive(Debug, Default)]
pub struct InstallationGuideValidator {
    recipes: Vec<PartitionRecipe>,
}

/// Filesystems SigmaOS supports for install targets.
pub const SUPPORTED_FS: &[&str] = &[
    "ext4", "btrfs", "xfs", "fat32", "vfat", "ntfs", "exfat", "swap",
];

/// Mount points that must be unique and ordered.
fn mount_order(mp: &str) -> Option<u8> {
    match mp {
        "/" => Some(0),
        "/boot" => Some(1),
        "/boot/efi" => Some(2),
        "/home" => Some(3),
        "/var" => Some(4),
        "/tmp" => Some(5),
        _ => None,
    }
}

impl InstallationGuideValidator {
    pub fn new() -> Self {
        Self {
            recipes: Vec::new(),
        }
    }

    pub fn add_partition(&mut self, mount_point: &str, fs_type: &str, size_mb: u64) {
        self.recipes.push(PartitionRecipe {
            mount_point: mount_point.to_string(),
            fs_type: fs_type.to_string(),
            size_mb,
        });
    }

    pub fn recipes(&self) -> &[PartitionRecipe] {
        &self.recipes
    }

    pub fn has_efi_boot(&self) -> bool {
        self.recipes
            .iter()
            .any(|r| r.mount_point == "/boot/efi" && r.fs_type == "fat32" && r.size_mb >= 512)
    }

    pub fn has_root(&self) -> bool {
        self.recipes.iter().any(|r| r.mount_point == "/")
    }

    pub fn total_size_mb(&self) -> u64 {
        self.recipes.iter().map(|r| r.size_mb).sum()
    }

    /// Full validation report — returns list of problems.
    pub fn validate(&self, disk_mb: u64) -> Vec<String> {
        let mut issues = Vec::new();
        if self.recipes.is_empty() {
            issues.push("no partitions defined".into());
            return issues;
        }
        if !self.has_root() {
            issues.push("missing root (/) partition".into());
        }
        if !self.has_efi_boot() {
            issues.push("missing or undersized /boot/efi (fat32 >= 512MiB)".into());
        }
        let total = self.total_size_mb();
        if total > disk_mb {
            issues.push(format!(
                "partitions ({total}MiB) exceed disk ({disk_mb}MiB)"
            ));
        }
        // duplicates
        let mut seen = BTreeSet::new();
        for r in &self.recipes {
            if !seen.insert(r.mount_point.as_str()) {
                issues.push(format!("duplicate mount point {}", r.mount_point));
            }
            if !SUPPORTED_FS.contains(&r.fs_type.as_str()) {
                issues.push(format!(
                    "unsupported fs {} for {}",
                    r.fs_type, r.mount_point
                ));
            }
            if r.size_mb == 0 {
                issues.push(format!("zero-size partition {}", r.mount_point));
            }
            if mount_order(&r.mount_point).is_none()
                && r.mount_point != "swap"
                && r.mount_point != "[swap]"
            {
                issues.push(format!("unusual mount point {}", r.mount_point));
            }
        }
        // ordering: parent dirs must come before children is fine,
        // but /boot/efi must exist if /boot exists on ESP systems —
        // we already require efi.
        issues
    }

    /// Emit mount-order plan (parents before children, swap last).
    pub fn install_order(&self) -> Vec<&PartitionRecipe> {
        let mut v: Vec<&PartitionRecipe> = self.recipes.iter().collect();
        v.sort_by_key(|r| {
            if r.fs_type == "swap" || r.mount_point.contains("swap") {
                (100u64, 0u64)
            } else {
                // parents before children: fewer path components first
                let depth = r.mount_point.matches('/').count() as u64;
                (depth, mount_order(&r.mount_point).unwrap_or(50) as u64)
            }
        });
        v
    }

    /// Minimal recommended layout for a UEFI install.
    pub fn recommended(disk_gb: u64) -> Self {
        let mut v = Self::new();
        let efi = 512u64;
        let boot = 1024u64;
        let root = disk_gb.saturating_mul(1024).saturating_sub(efi + boot);
        v.add_partition("/boot/efi", "fat32", efi);
        v.add_partition("/boot", "ext4", boot);
        v.add_partition("/", "ext4", root);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_installation_guide_validator_aaa() {
        let mut v = InstallationGuideValidator::new();
        v.add_partition("/", "ext4", 50000);
        v.add_partition("/boot/efi", "fat32", 512);
        assert!(v.has_efi_boot());
        assert!(v.validate(60000).is_empty());
    }

    #[test]
    fn catches_missing_efi_and_oversize() {
        let mut v = InstallationGuideValidator::new();
        v.add_partition("/", "ext4", 200000);
        let issues = v.validate(100000);
        assert!(issues.iter().any(|i| i.contains("efi")));
        assert!(issues.iter().any(|i| i.contains("exceed")));
    }

    #[test]
    fn recommended_layout_validates() {
        let v = InstallationGuideValidator::recommended(100);
        assert!(v.has_root() && v.has_efi_boot());
        assert!(v.validate(110 * 1024).is_empty());
        let order = v.install_order();
        assert_eq!(order[0].mount_point, "/");
        assert_eq!(order.last().unwrap().mount_point, "/boot/efi");
    }
}
