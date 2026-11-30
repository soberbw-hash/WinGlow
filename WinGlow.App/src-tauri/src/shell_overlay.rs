use crate::{
    registry::{self, Entry, Scope, Slot, StoredValue, WindowsRegistry},
    transaction::{self, Journal, ValueStore},
};
use anyhow::{Result, bail};
use std::{fs, path::PathBuf};

const ICON: &str = "WinGlow-TransparentOverlay-v4.ico";
const LEGACY_ALPHA_ICON: &str = "WinGlow-TransparentOverlay-v3.ico";
const LEGACY_MASK_ICON: &str = "WinGlow-TransparentOverlay-v2.ico";
const OLD_ICON: &str = "WinGlow-TransparentOverlay.ico";
const LEGACY_SHANGHAO: &str = "%SystemRoot%\\System32\\imageres.dll,197";

fn windows_icon(name: &str) -> Result<PathBuf> {
    Ok(crate::explorer::windows_directory()?.join(name))
}

pub fn reference() -> Result<String> {
    Ok(format!("{},0", windows_icon(ICON)?.display()))
}

fn matches_icon(value: &str, path: &str) -> bool {
    value
        .strip_suffix(",0")
        .unwrap_or(value)
        .eq_ignore_ascii_case(path)
}

pub fn is_current(value: Option<&StoredValue>) -> Result<bool> {
    let path = windows_icon(ICON)?;
    Ok(value
        .and_then(registry::as_string)
        .is_some_and(|value| matches_icon(&value, &path.to_string_lossy())))
}

pub fn is_ours(slot: &Slot, value: &StoredValue) -> Result<bool> {
    let Some(value) = registry::as_string(value) else {
        return Ok(false);
    };
    match slot.scope {
        Scope::MachineIconOverrides => {
            let windows = crate::explorer::windows_directory()?;
            Ok([ICON, LEGACY_ALPHA_ICON, LEGACY_MASK_ICON, OLD_ICON]
                .iter()
                .any(|name| matches_icon(&value, &windows.join(name).to_string_lossy())))
        }
        Scope::IconOverrides => Ok(matches_icon(
            &value,
            &crate::font_engine::data_root()?
                .join("transparent.ico")
                .to_string_lossy(),
        )),
        _ => Ok(false),
    }
}

pub fn is_icon_slot(slot: &Slot) -> bool {
    matches!(
        slot.scope,
        Scope::IconOverrides | Scope::MachineIconOverrides
    )
}

pub fn from_shanghao(value: Option<&StoredValue>) -> bool {
    let Some(value) = value.and_then(registry::as_string) else {
        return false;
    };
    value.eq_ignore_ascii_case(LEGACY_SHANGHAO)
        || std::env::var_os("ProgramData").is_some_and(|root| {
            let directory = PathBuf::from(root).join("ShangHao");
            [
                "transparent-overlay.ico",
                "transparent-overlay-v2.ico",
                "transparent-overlay-v3.ico",
            ]
            .iter()
            .any(|name| matches_icon(&value, &directory.join(name).to_string_lossy()))
        })
}

pub fn can_enable(
    slot: &Slot,
    user: Option<&StoredValue>,
    machine: Option<&StoredValue>,
) -> Result<bool> {
    if from_shanghao(machine) {
        return Ok(false);
    }
    let user_slot = registry::slot(Scope::IconOverrides, &slot.name);
    user.map_or(Ok(true), |value| is_ours(&user_slot, value))
}

fn icon_bytes() -> Vec<u8> {
    // Explorer can paint an effectively empty overlay black in large icon views.
    // A tiny pale mark keeps the overlay non-empty and matches the fallback AND mask.
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut frames = Vec::new();
    for size in sizes {
        let xor_bytes = size * size * 4;
        let mask_stride = size.div_ceil(32) * 4;
        let mask_bytes = mask_stride * size;
        let offset = 6 + sizes.len() as u32 * 16 + frames.len() as u32;
        ico.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((40 + xor_bytes + mask_bytes).to_le_bytes());
        ico.extend(offset.to_le_bytes());
        frames.extend(40u32.to_le_bytes());
        frames.extend(size.to_le_bytes());
        frames.extend((size * 2).to_le_bytes());
        frames.extend([1, 0, 32, 0]);
        frames.extend(0u32.to_le_bytes());
        frames.extend(xor_bytes.to_le_bytes());
        frames.extend([0; 16]);
        let pixels = frames.len();
        let mask = pixels + xor_bytes as usize;
        frames.resize(mask, 0);
        frames.resize(mask + mask_bytes as usize, 255);
        let mark_side = (size / 24).max(1);
        for y in 1..=mark_side {
            for x in 1..=mark_side {
                let pixel = pixels + ((y * size + x) * 4) as usize;
                frames[pixel..pixel + 4].copy_from_slice(&[246, 235, 225, 255]);
                frames[mask + (y * mask_stride + x / 8) as usize] &= !(128 >> (x % 8));
            }
        }
    }
    ico.extend(frames);
    ico
}

pub fn available() -> Result<bool> {
    Ok(fs::read(windows_icon(ICON)?).is_ok_and(|bytes| bytes == icon_bytes()))
}

pub fn prepare() -> Result<()> {
    let path = windows_icon(ICON)?;
    let bytes = icon_bytes();
    if !path.exists() {
        transaction::persist_new(&path, &bytes)?;
    }
    if fs::read(&path)? != bytes {
        bail!("透明图标资源校验失败。");
    }
    Ok(())
}

/// Bulk restore only restores settings while WinGlow still owns the live value.
pub fn protect_restore(entries: Vec<Entry>) -> Result<Vec<Entry>> {
    let mut result = Vec::new();
    for mut entry in entries {
        if is_icon_slot(&entry.slot) {
            let Some(current) = WindowsRegistry.read(&entry.slot)? else {
                continue;
            };
            if !is_ours(&entry.slot, &current)? {
                continue;
            }
            entry.value = previous_owner(&entry.slot)?;
        }
        result.push(entry);
    }
    Ok(result)
}

fn original_value(slot: &Slot, value: Option<StoredValue>) -> Result<Option<StoredValue>> {
    let Some(value) = value else { return Ok(None) };
    if is_ours(slot, &value)? || from_shanghao(Some(&value)) {
        return Ok(None);
    }
    Ok(Some(value))
}

pub fn previous_owner(slot: &Slot) -> Result<Option<StoredValue>> {
    for dir in transaction::backup_directories(&crate::font_engine::backup_root()?)? {
        if !dir.join("committed").is_file() || dir.join("undone").is_file() {
            continue;
        }
        if let Some(previous) = acquisition_baseline(slot, transaction::read_journal(&dir)?)? {
            return Ok(previous);
        }
    }
    Ok(None)
}

// Find the most recent acquisition, skipping writes that only migrated our icon.
fn acquisition_baseline(slot: &Slot, journal: Journal) -> Result<Option<Option<StoredValue>>> {
    for (before, after) in journal.before.into_iter().zip(journal.after) {
        if before.slot != *slot {
            continue;
        }
        if let Some(written) = after.value.as_ref()
            && is_ours(slot, written)?
        {
            if let Some(previous) = before.value.as_ref()
                && is_ours(slot, previous)?
            {
                return Ok(None);
            }
            return Ok(Some(original_value(slot, before.value)?));
        }
        break;
    }
    Ok(None)
}

fn still_matches_write(
    slot: &Slot,
    current: Option<&StoredValue>,
    written: Option<&StoredValue>,
) -> Result<bool> {
    if from_shanghao(current) {
        return Ok(false);
    }
    if current == written {
        return Ok(true);
    }
    match (current, written) {
        (Some(current), Some(written)) => Ok(is_ours(slot, current)? && is_ours(slot, written)?),
        _ => Ok(false),
    }
}

/// Positional before/after entries are validated when the journal is read.
pub fn undo_entries(journal: Journal) -> Result<Vec<Entry>> {
    undo_in_store(journal, &WindowsRegistry, || {
        prepare()?;
        reference()
    })
}

fn undo_in_store(
    journal: Journal,
    store: &impl ValueStore,
    mut current_reference: impl FnMut() -> Result<String>,
) -> Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for (mut before, after) in journal.before.into_iter().zip(journal.after) {
        if is_icon_slot(&before.slot) {
            let current = store.read(&before.slot)?;
            if !still_matches_write(&before.slot, current.as_ref(), after.value.as_ref())? {
                continue;
            }
            if let Some(value) = &before.value {
                if from_shanghao(Some(value)) {
                    before.value = None;
                } else if is_ours(&before.slot, value)? {
                    before.value = match before.slot.scope {
                        Scope::MachineIconOverrides => {
                            Some(registry::string(&current_reference()?))
                        }
                        _ => None, // Do not put back the obsolete per-user overlay.
                    };
                }
            }
        }
        entries.push(before);
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct OverlayStore(BTreeMap<Slot, StoredValue>);

    impl ValueStore for OverlayStore {
        fn read(&self, slot: &Slot) -> Result<Option<StoredValue>> {
            Ok(self.0.get(slot).cloned())
        }

        fn write(&mut self, _: &Entry) -> Result<()> {
            unreachable!("Restoring an overlay is planned before it is written");
        }
    }

    fn snapshot(slot: &Slot, before: Option<StoredValue>, after: Option<StoredValue>) -> Journal {
        let entry = |value| Entry {
            slot: slot.clone(),
            value,
        };
        Journal {
            version: 1,
            operation: "tweak:shortcut-arrow".into(),
            before: vec![entry(before)],
            after: vec![entry(after)],
            desktop_labels_before: None,
        }
    }

    #[test]
    fn all_frames_have_a_tiny_mark_and_matching_fallback_masks() {
        let bytes = icon_bytes();
        let word = |at| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
        let dword = |at| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(word(4), 10);
        for i in 0..word(4) as usize {
            let entry = 6 + i * 16;
            let dib = dword(entry + 12);
            let width = dword(dib + 4);
            let mask = dib + 40 + dword(dib + 20);
            let end = dib + dword(entry + 8);
            assert_eq!(word(entry + 6), 32);
            assert_eq!(word(dib + 14), 32);
            assert_eq!(mask - (dib + 40), width * width * 4);
            let side = (width / 24).max(1);
            let stride = width.div_ceil(32) * 4;
            for y in 0..width {
                for x in 0..width {
                    let marked = (1..=side).contains(&x) && (1..=side).contains(&y);
                    let pixel = dib + 40 + (y * width + x) * 4;
                    let opaque = bytes[mask + y * stride + x / 8] & (128 >> (x % 8)) == 0;
                    assert_eq!(opaque, marked);
                    assert_eq!(
                        &bytes[pixel..pixel + 4],
                        if marked {
                            &[246, 235, 225, 255]
                        } else {
                            &[0; 4]
                        }
                    );
                }
            }
            assert_eq!(dword(dib + 8), 2 * width);
            assert_eq!(end - mask, width.div_ceil(32) * 4 * width);
        }
    }

    #[test]
    fn undo_can_follow_our_icon_migration_and_leaves_peer_writes_alone() {
        let slot = registry::slot(Scope::MachineIconOverrides, "29");
        let old = registry::string(&format!("{},0", windows_icon(OLD_ICON).unwrap().display()));
        let new = registry::string(&reference().unwrap());
        let shanghao = registry::string(LEGACY_SHANGHAO);
        let custom = registry::string(r"C:\OtherApp\overlay.ico,0");
        assert!(still_matches_write(&slot, Some(&new), Some(&old)).unwrap());
        assert!(!still_matches_write(&slot, Some(&shanghao), Some(&old)).unwrap());
        assert!(!still_matches_write(&slot, Some(&custom), Some(&new)).unwrap());
        assert!(still_matches_write(&slot, None, None).unwrap());
        assert!(original_value(&slot, Some(shanghao)).unwrap().is_none());
    }

    #[test]
    fn acquisition_preserves_custom_original_and_migration_never_restores_an_old_icon() {
        for name in ["29", "77"] {
            let slot = registry::slot(Scope::MachineIconOverrides, name);
            let old = registry::string(&format!("{},0", windows_icon(OLD_ICON).unwrap().display()));
            let new = registry::string(&reference().unwrap());
            let custom = registry::string(r"C:\OtherApp\overlay.ico,0");
            let peer = registry::string(LEGACY_SHANGHAO);
            let store = |value| OverlayStore(BTreeMap::from([(slot.clone(), value)]));
            assert_eq!(
                acquisition_baseline(
                    &slot,
                    snapshot(&slot, Some(custom.clone()), Some(old.clone()))
                )
                .unwrap(),
                Some(Some(custom.clone()))
            );
            assert_eq!(
                acquisition_baseline(&slot, snapshot(&slot, Some(old.clone()), Some(new.clone())))
                    .unwrap(),
                None
            );
            let migrated = undo_in_store(
                snapshot(&slot, Some(old.clone()), Some(new.clone())),
                &store(new.clone()),
                reference,
            )
            .unwrap();
            assert_eq!(migrated[0].value, Some(new.clone()));
            for external in [custom, peer.clone()] {
                let result = undo_in_store(
                    snapshot(&slot, Some(old.clone()), Some(new.clone())),
                    &store(external),
                    reference,
                )
                .unwrap();
                assert!(result.is_empty());
            }
            let historical_overlap = undo_in_store(
                snapshot(&slot, Some(peer), Some(new.clone())),
                &store(new),
                reference,
            )
            .unwrap();
            assert_eq!(historical_overlap[0].value, None);
        }
    }

    #[test]
    fn undo_migration_does_not_reinstall_legacy_user_overlay() {
        let slot = registry::slot(Scope::IconOverrides, "29");
        let legacy = registry::string(&format!(
            "{},0",
            crate::font_engine::data_root()
                .unwrap()
                .join("transparent.ico")
                .display()
        ));
        let result = undo_in_store(
            snapshot(&slot, Some(legacy), None),
            &OverlayStore(BTreeMap::new()),
            || unreachable!("No replacement is needed for the per-user registration"),
        )
        .unwrap();
        assert_eq!(result[0].value, None);
    }

    #[test]
    fn first_owner_keeps_the_registration_in_both_activation_orders() {
        for name in ["29", "77"] {
            let slot = registry::slot(Scope::MachineIconOverrides, name);
            let win_glow = registry::string(&reference().unwrap());
            let shanghao = registry::string(LEGACY_SHANGHAO);
            let custom = registry::string(r"C:\OtherApp\overlay.ico,0");
            assert!(!can_enable(&slot, None, Some(&shanghao)).unwrap());
            assert!(!can_enable(&slot, Some(&custom), None).unwrap());
            assert!(can_enable(&slot, None, Some(&win_glow)).unwrap());
            // ShangHao's apply predicate excludes a machine value owned by WinGlow.
            assert!(is_ours(&slot, &win_glow).unwrap());
            assert!(!is_ours(&slot, &shanghao).unwrap());
        }
    }
}
