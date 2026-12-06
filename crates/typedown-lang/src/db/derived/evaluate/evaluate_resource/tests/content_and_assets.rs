use crate::db::types::{
  AssetKind, File, FileHandle, FileMetadata, Project, Symbol, SymbolKind, TdObjEnum, TdRuntimeObj,
};
use crate::db::{
  QueryStorage, TypedownDatabase,
  derived::evaluate::evaluate_resource::evaluate_resource,
  derived::name_resolver::file_symbol::file_symbol,
  fixtures::{load_vault_fixture, make_blob_obj},
};
use std::path::PathBuf;

// A math field evaluates to TdMathObj with the correct value
#[test]
fn evaluate_math_field() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_math_eval.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let formula = obj
    .get_owned_field(&db, "formula")
    .expect("should have formula field");
  let math_obj = formula.as_td_math_obj().expect("expected TdMathObj");
  assert_eq!(math_obj.value(&db), "E = mc^2");
}

// _content is injected from the markdown body and evaluates to a string
#[test]
fn evaluate_content_field() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_with_content.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let content = obj
    .get_builtin_field(&db, "_content")
    .expect("should have _content field");
  let string_obj = content.as_td_string_obj().expect("expected TdStrObj");
  assert!(string_obj.value(&db).contains("Hello world"));
}

// String field with inline math evaluates to a concatenated string
#[test]
fn evaluate_string_with_inline_math() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "str_with_inline_math.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let name = obj
    .get_owned_field(&db, "name")
    .expect("should have name field");
  let string_obj = name.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(string_obj.value(&db), "The judgment $\\vdash$ holds");
}

// String field with multiple inline math expressions evaluates to a concatenated string
#[test]
fn evaluate_string_with_multiple_inline_math() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "str_with_multiple_math.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let name = obj
    .get_owned_field(&db, "name")
    .expect("should have name field");
  let string_obj = name.as_td_string_obj().expect("expected TdStrObj");
  let value = string_obj.value(&db);
  assert!(
    value.contains("$\\Gamma \\vdash J$") && value.contains("$\\Gamma \\vdash K$"),
    "expected math content wrapped in $ delimiters, got: {}",
    value
  );
}

// An asset symbol evaluates to a TdBlobObj with the correct format field
#[test]
fn evaluate_asset_produces_blob() {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let path = PathBuf::from("/vault/_assets/photo.png");
  let file = File::new(&db, FileHandle::Path(path.clone(), FileMetadata::default()));
  let project = Project::new(
    &db,
    PathBuf::from("/vault"),
    [(path, file)].into_iter().collect(),
    None,
  );
  let symbol = Symbol::new(&db, SymbolKind::Asset(AssetKind::Png, project, file));

  let result = evaluate_resource(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "should have no diagnostics"
  );
  let obj = result.value(&db).expect("should produce a blob object");
  assert!(obj.as_td_blob_obj().is_some(), "expected TdBlobObj");

  let format = obj
    .get_owned_field(&db, "format")
    .expect("should have format field");
  let format_string = format.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(format_string.value(&db), "png");
}

// An SVG file in the fixture vault is loaded as an asset and evaluates to a blob
#[test]
fn asset_file_loaded_and_evaluated() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "icon.svg");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a symbol");

  assert!(symbol.kind(&db).is_asset(), "should be an asset symbol");

  let result = evaluate_resource(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "should have no diagnostics"
  );
  let obj = result.value(&db).expect("should produce a blob object");
  assert!(obj.as_td_blob_obj().is_some(), "expected TdBlobObj");

  let format = obj
    .get_owned_field(&db, "format")
    .expect("should have format field");
  let format_string = format.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(format_string.value(&db), "svg");
}

// Each AssetKind produces the correct format string
#[test]
fn blob_format_matches_asset_kind() {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let file = File::new(
    &db,
    FileHandle::Path(PathBuf::from("/dummy"), FileMetadata::default()),
  );

  let cases = [
    (AssetKind::Pdf, "pdf"),
    (AssetKind::Svg, "svg"),
    (AssetKind::Png, "png"),
    (AssetKind::Jpg, "jpg"),
    (AssetKind::Webp, "webp"),
    (AssetKind::UnknownBinary, "unknown"),
  ];

  for (kind, expected_format) in cases {
    let blob = make_blob_obj(&db, kind, file);
    let format = TdObjEnum::from(blob)
      .get_owned_field(&db, "format")
      .expect("should have format");
    let format_string = format.as_td_string_obj().expect("expected TdStrObj");
    assert_eq!(
      format_string.value(&db),
      expected_format,
      "format mismatch for {:?}",
      kind
    );
  }
}
