use super::utils::{get_host_state_snapshot, set_open_file, setup};

/* File Rename Lifecycle */

// After on_did_rename_file, the new path is tracked and the old path is removed
#[test]
fn analysis_host_should_update_tracked_paths_on_file_rename() {
  let (dir, mut host) = setup();
  let root = dir.path().to_path_buf();
  let old_path = root.join("_types/Person.td");
  let new_path = root.join("_types/Human.td");

  std::fs::rename(&old_path, &new_path).unwrap();
  host.on_did_rename_file(old_path, new_path);

  let output = get_host_state_snapshot(&host, &root);
  assert_eq!(
    output,
    r#"CONFIG_ROOT_MATCHES true
FILE _types/Human.td parsed=true symbol=true
FILE typedown.yaml parsed=true symbol=true"#
  );
}

// After rename, parse_file and file_symbol resolve cleanly for the new path
#[test]
fn analysis_host_should_parse_and_resolve_symbol_for_renamed_file() {
  let (dir, mut host) = setup();
  let root = dir.path().to_path_buf();
  let old_path = root.join("_types/Person.td");
  let new_path = root.join("_types/Human.td");

  std::fs::rename(&old_path, &new_path).unwrap();
  host.on_did_rename_file(old_path, new_path);

  let output = get_host_state_snapshot(&host, &root);
  assert_eq!(
    output,
    r#"CONFIG_ROOT_MATCHES true
FILE _types/Human.td parsed=true symbol=true
FILE typedown.yaml parsed=true symbol=true"#
  );
}

// After rename, vault configuration root directory remains unchanged
#[test]
fn analysis_host_should_preserve_vault_configuration_root_on_file_rename() {
  let (dir, mut host) = setup();
  let root = dir.path().to_path_buf();
  let old_path = root.join("_types/Person.td");
  let new_path = root.join("_types/Human.td");

  std::fs::rename(&old_path, &new_path).unwrap();
  host.on_did_rename_file(old_path, new_path);

  let output = get_host_state_snapshot(&host, &root);
  assert_eq!(
    output,
    r#"CONFIG_ROOT_MATCHES true
FILE _types/Human.td parsed=true symbol=true
FILE typedown.yaml parsed=true symbol=true"#
  );
}

// Renaming a file while open in the editor transfers its in-memory rope to the new path
#[test]
fn analysis_host_should_transfer_open_editor_rope_on_file_rename() {
  let (dir, mut host) = setup();
  let root = dir.path().to_path_buf();
  let old_path = root.join("_types/Person.td");
  let new_path = root.join("_types/Human.td");

  let edited = r#"---
_type: schema
properties:
  name:
    type: string
  age:
    type: number
---
"#;
  set_open_file(&mut host, old_path.clone(), edited);

  std::fs::rename(&old_path, &new_path).unwrap();
  host.on_did_rename_file(old_path, new_path);

  let output = get_host_state_snapshot(&host, &root);
  assert_eq!(
    output,
    r#"CONFIG_ROOT_MATCHES true
FILE _types/Human.td parsed=true symbol=true
FILE typedown.yaml parsed=true symbol=true
OPEN _types/Human.td -> "---\n_type: schema\nproperties:\n  name:\n    type: string\n  age:\n    type: number\n---\n""#
  );
}
