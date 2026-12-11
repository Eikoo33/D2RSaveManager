//! Index of the API golden files: their requests, in their order of execution.

/// Names of the golden exchanges of `backend/testdata/golden/api/<language>/`, in the order
/// they are sent (the order they were recorded in).
pub const API_REQUESTS: [&str; 132] = [
    "status",
    "settings",
    "backup",
    "backup-runs",
    "backup-runs-page1-size0",
    "scans",
    "scans-page-negative-size500",
    "folders",
    "characters",
    "characters-folder-active",
    "characters-folder-Archive",
    "characters-folder-unknown",
    "character-Eikar",
    "character-Lydia",
    "character-Mule-OneHand",
    "character-MuleItemIII",
    "character-MuleItemV",
    "character-MuleItemVI",
    "character-TotoI",
    "character-Archive-Lydia",
    "character-name-lowercase",
    "stashes",
    "stash-ModernSharedStashSoftCoreV2",
    "stash-unknown",
    "unique-275",
    "unique-367",
    "unique-400",
    "set-Mavina",
    "set-Aldur",
    "set-Immortal-King",
    "items",
    "items-page1-size10",
    "items-page-negative-size5",
    "items-page-beyond",
    "items-q-shako",
    "items-q-fire-resist",
    "items-q-ber-or-jah",
    "items-q-ring-not-magic",
    "items-q-phrase",
    "items-q-unclosed-quote",
    "items-q-accents-case",
    "items-q-owner",
    "items-q-lone-dash",
    "items-q-no-result",
    "items-category-ring",
    "items-category-char",
    "items-category-char-code",
    "items-quality-unique",
    "items-quality-runeword",
    "items-scope-active",
    "items-scope-archived",
    "items-owner",
    "items-ethereal",
    "items-min-sockets-4",
    "items-sort-owner",
    "items-sort-quality",
    "items-sort-level",
    "items-combined",
    "items-export-json",
    "error-character-unknown",
    "error-character-unknown-folder",
    "error-character-missing-name",
    "error-stash-missing-id",
    "error-unique-unknown",
    "error-unique-not-a-number",
    "error-unique-missing-id",
    "error-set-unknown",
    "error-set-missing-key",
    "error-items-min-sockets-not-a-number",
    "error-items-ethereal-invalid",
    "error-items-page-not-a-number",
    "error-items-export-unknown-format",
    "error-items-export-missing-format",
    "error-scans-size-not-a-number",
    "error-route-unknown",
    "error-method-not-allowed",
    "error-settings-live-out-of-range",
    "error-settings-interval-out-of-range",
    "error-settings-malformed-json",
    "error-backup-enabled-without-dir",
    "error-backup-daily-time",
    "error-backup-interval-out-of-range",
    "error-backup-git-message-multiline",
    "error-backup-relative-dir",
    "error-backup-dir-inside-saves",
    "error-backup-run-without-dir",
    "error-move-no-character",
    "error-move-unknown-target",
    "error-move-invalid-target",
    "error-move-same-folder",
    "error-move-unknown-character",
    "error-move-file-exists",
    "error-folder-create-exists",
    "error-folder-create-missing-name",
    "error-folder-create-reserved-name",
    "error-folder-rename-unknown",
    "error-folder-delete-unknown",
    "error-folder-delete-not-empty",
    "item-move-preview-cell",
    "item-move-preview-first-free",
    "item-move-preview-equipped",
    "item-move-preview-stash-tab",
    "item-move-preview-series",
    "item-move-preview-series-refused",
    "item-move-preview-series-cells",
    "item-move-preview-series-equipped",
    "error-item-move-series-empty",
    "error-item-move-unknown-item",
    "error-item-move-unknown-character",
    "error-item-move-invalid-place",
    "error-item-move-missing-place",
    "error-item-move-target-not-in-save",
    "error-item-move-version-mismatch",
    "error-item-move-cell-occupied",
    "error-item-move-equip-refused",
    "error-item-move-item-changed",
    "error-item-move-unknown-folder",
    "buffer-empty",
    "buffer-add",
    "buffer-add-archived",
    "error-buffer-already-in",
    "error-buffer-source-not-allowed",
    "error-buffer-unknown-folder",
    "error-buffer-invalid-item",
    "error-buffer-missing-item",
    "buffer",
    "buffer-remove",
    "error-buffer-invalid-reference",
    "error-buffer-unknown-reference",
    "buffer-clear",
    "item-move",
    "rescan",
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::API_REQUESTS;

    #[test]
    fn the_index_names_each_golden_file_of_each_language_once() {
        let index: BTreeSet<&str> = API_REQUESTS.into_iter().collect();
        assert_eq!(index.len(), API_REQUESTS.len());
        for language in ["en", "fr"] {
            let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../testdata/golden/api")
                .join(language);
            let files: BTreeSet<String> = std::fs::read_dir(folder)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            let indexed: BTreeSet<String> =
                index.iter().map(|name| format!("{name}.json")).collect();
            assert_eq!(indexed, files, "testdata/golden/api/{language}");
        }
    }
}
