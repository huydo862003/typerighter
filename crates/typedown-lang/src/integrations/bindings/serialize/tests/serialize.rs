use super::super::*;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::types::*;
use crate::tests::utils::fixture::*;
use std::collections::BTreeMap;
use std::path::PathBuf;
use typedown_incremental::query_derived;
use typedown_types::either::Either;
use typedown_types::istr::IStr;

#[query_derived(TypedownDatabase)]
fn make_product_obj<'db>(
  db: &'db TypedownDatabase,
  product_typ: TdTypEnum<'db>,
  file_symbol: Option<Symbol>,
  fields: Vec<(String, Either<ProjectRedNode, TdObjEnum<'db>>)>,
) -> TdProductObj<'db> {
  TdProductObj::new(
    db,
    product_typ,
    file_symbol,
    BTreeMap::new(),
    fields
      .into_iter()
      .map(|(k, v)| (IStr::new(&k), v))
      .collect(),
  )
}

/* special number values */

// NaN serializes as {"_type": "nan"} since JSON has no NaN literal
#[test]
fn serialize_nan_should_produce_nan_kind() {
  let (db, project, _) = load_local_vault(file!(), "my_vault", "valid_person.td");
  let obj = TdObjEnum::from(make_number_obj(&db, f64::NAN.to_bits()).get());
  let value = serialize_value(&db, project, &obj);
  assert_eq!(value["_type"], "nan");
}

// Infinity serializes as {"_type": "inf"}
#[test]
fn serialize_infinity_should_produce_inf_kind() {
  let (db, project, _) = load_local_vault(file!(), "my_vault", "valid_person.td");
  let obj = TdObjEnum::from(make_number_obj(&db, f64::INFINITY.to_bits()).get());
  let value = serialize_value(&db, project, &obj);
  assert_eq!(value["_type"], "inf");
}

// Negative infinity serializes as {"_type": "-inf"}
#[test]
fn serialize_neg_infinity_should_produce_neg_inf_kind() {
  let (db, project, _) = load_local_vault(file!(), "my_vault", "valid_person.td");
  let obj = TdObjEnum::from(make_number_obj(&db, f64::NEG_INFINITY.to_bits()).get());
  let value = serialize_value(&db, project, &obj);
  assert_eq!(value["_type"], "-inf");
}

/* math objects */

// Math object serializes with _type and value fields
#[test]
fn serialize_math_should_produce_math_kind_with_value() {
  let (db, project, _) = load_local_vault(file!(), "my_vault", "valid_person.td");
  let obj = TdObjEnum::from(TdMathObj::new(&db, "$E = mc^2$".to_string()));
  let value = serialize_value(&db, project, &obj);
  assert_eq!(value["_type"], "math");
  assert_eq!(value["value"], "$E = mc^2$");
}

/* product objects */

// Product objects serialize with _type "product" and a fields map
#[test]
fn serialize_product_should_produce_product_kind_with_fields() {
  let (db, project, _) = load_local_vault(file!(), "my_vault", "valid_person.td");
  let string_typ: TdTypEnum = TdStringTyp::get(&db).into();
  let number_typ: TdTypEnum = TdNumberTyp::get(&db).into();
  let inner = make_product_obj(&db, string_typ, None, vec![]).get();
  let fields = vec![("inner".to_string(), Either::Right(TdObjEnum::from(inner)))];
  let outer = make_product_obj(&db, number_typ, None, fields).get();
  let value = serialize_value(&db, project, &TdObjEnum::from(outer));
  assert_eq!(value["_type"], "product");
  assert!(value["fields"].is_object());
}

/* blob objects */

// Blob serializes with _type "blob", format, and handle
#[test]
fn serialize_blob_should_produce_blob_kind_with_format_and_handle() {
  let (mut db, project, _) = load_local_vault(file!(), "my_vault", "valid_person.td");
  let path = PathBuf::from("/vault/_assets/photo.png");
  let file = File::new(&mut db, FileHandle::Path(path, FileMetadata::default()));
  let blob = make_blob_obj(&db, AssetKind::Png, file).get();
  let obj = TdObjEnum::from(blob);
  let value = serialize_value(&db, project, &obj);
  assert_eq!(value["_type"], "blob");
  assert_eq!(value["format"], "png");
  assert_eq!(value["handle"]["path"], "/vault/_assets/photo.png");
}

/* computed fields */

// Computed field (string concatenation) appears in serialized fields
#[test]
fn serialize_computed_field_should_appear_in_fields() {
  let (db, project, file) = load_local_vault(file!(), "my_vault", "computed_resource.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate resource");
  let value = serialize_value(&db, project, obj);
  assert_eq!(
    value["fields"]["fullName"], "Alice Smith",
    "computed field should appear in serialized fields: {value}"
  );
}

// Computed field that reads instance fields via self-reference resolves correctly
#[test]
fn serialize_computed_field_accessing_instance_fields_should_resolve() {
  let (db, project, file) =
    load_local_vault(file!(), "my_vault", "computed_field_access_resource.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate resource");
  let value = serialize_value(&db, project, obj);
  assert_eq!(
    value["fields"]["fullName"], "Alice Smith",
    "computed field accessing r.firstName/r.lastName should resolve: {value}"
  );
}

// Computed field using vault.from_nodes().count() produces a number
#[test]
fn serialize_computed_vault_query_should_produce_number() {
  let (db, project, file) =
    load_local_vault(file!(), "my_vault", "computed_vault_query_resource.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate resource");
  let value = serialize_value(&db, project, obj);
  // personCount is computed via vault.from_nodes(Person).count()
  // The vault has 3 Person instances
  assert!(
    value["fields"]["personCount"].is_number(),
    "computed vault query should produce a number: {value}"
  );
}

// Computed follow_back field terminates without infinite loop
#[test]
fn serialize_computed_backref_should_terminate_and_produce_list() {
  let (db, project, file) = load_local_vault(file!(), "my_vault", "backref_parent.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate resource");
  // This must terminate - computed field returns list of schema objects via follow_back
  let value = serialize_value(&db, project, obj);
  assert!(
    value["fields"]["children"].is_array(),
    "computed backref should produce a list: {value}"
  );
}

// Serializing all vault resources with computed backrefs terminates
#[test]
fn serialize_all_vault_resources_should_terminate() {
  // Catches infinite loops from computed backref chains
  let (db, project, _) = load_local_vault(file!(), "my_vault", "backref_parent.td");
  for file in project.value(&db).files.values() {
    let Some(symbol) = file_symbol(&db, project, *file).get().value(&db).value else {
      continue;
    };
    let Some(obj) = evaluate_resource(&db, symbol)
      .get()
      .value(&db)
      .value
      .clone()
    else {
      continue;
    };
    // Must terminate for every resource
    let _ = serialize_value(&db, project, &obj);
  }
}

/* follow_back queries */

// computed_vault_query fixture vault:
// Author (computed books via follow_back), Book (author field), Tag (computed books + bookCount)
// Alice has book_one, book_two; Bob has book_three
// Fiction has book_one, book_two; Nonfiction has book_three

const COMPUTED_VAULT_QUERY: &str = "fixtures/computed_vault_query";

// follow_back returns all matching instances including subtypes
#[test]
fn serialize_follow_back_should_return_all_matching_instances() {
  let (db, project, file) = load_local_vault(file!(), COMPUTED_VAULT_QUERY, "alice.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate alice");
  let value = serialize_value(&db, project, obj);
  let books = &value["fields"]["books"];
  assert!(books.is_array(), "books should be a list: {value}");
  // 2 Books + 1 Textbook (extends Book)
  assert_eq!(
    books.as_array().unwrap().len(),
    3,
    "Alice should have 3 books (including subtypes): {value}"
  );
}

// follow_back returns a single match when only one instance references this node
#[test]
fn serialize_follow_back_single_match_should_return_one_item() {
  let (db, project, file) = load_local_vault(file!(), COMPUTED_VAULT_QUERY, "bob.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate bob");
  let value = serialize_value(&db, project, obj);
  let books = &value["fields"]["books"];
  assert!(books.is_array(), "books should be a list: {value}");
  assert_eq!(
    books.as_array().unwrap().len(),
    1,
    "Bob should have 1 book: {value}"
  );
}

// vault.from_nodes().count() on a tag returns the count of referencing books
#[test]
fn serialize_computed_count_should_reflect_referencing_instances() {
  let (db, project, file) = load_local_vault(file!(), COMPUTED_VAULT_QUERY, "fiction.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate fiction tag");
  let value = serialize_value(&db, project, obj);
  assert_eq!(
    value["fields"]["bookCount"], 2.0,
    "Fiction tag should count 2 books: {value}"
  );
}

// Count includes subtype instances (Textbook extends Book)
#[test]
fn serialize_computed_count_should_include_subtypes() {
  let (db, project, file) = load_local_vault(file!(), COMPUTED_VAULT_QUERY, "nonfiction.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate nonfiction tag");
  let value = serialize_value(&db, project, obj);
  // 1 Book + 1 Textbook (extends Book)
  assert_eq!(
    value["fields"]["bookCount"], 2.0,
    "Nonfiction tag should count 2 books (including subtypes): {value}"
  );
}

// from_nodes() includes instances of subtypes
#[test]
fn serialize_from_nodes_should_include_subtypes() {
  // Author.books uses follow_back(Book, "author")
  // Textbook extends Book, so textbook_one (by alice) should be included
  let (db, project, file) = load_local_vault(file!(), COMPUTED_VAULT_QUERY, "alice.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate alice");
  let value = serialize_value(&db, project, obj);
  let books = &value["fields"]["books"];
  // book_one, book_two (Book) + textbook_one (Textbook extends Book)
  assert_eq!(
    books.as_array().unwrap().len(),
    3,
    "follow_back should include subtypes: {value}"
  );
}

// follow_back finds instances via an inherited field declared on a parent schema
#[test]
fn serialize_follow_back_should_find_instances_via_inherited_field() {
  // Textbook extends Book. Book declares "tag: Tag?"
  // Tag.textbooks uses follow_back(Textbook, "tag")
  // Should find textbook_one (tag: nonfiction) via inherited "tag" field
  let (db, project, file) = load_local_vault(file!(), COMPUTED_VAULT_QUERY, "nonfiction.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate nonfiction tag");
  let value = serialize_value(&db, project, obj);
  let textbooks = &value["fields"]["textbooks"];
  assert!(textbooks.is_array(), "textbooks should be a list: {value}");
  assert_eq!(
    textbooks.as_array().unwrap().len(),
    1,
    "follow_back(Textbook, 'tag') should find textbook_one via inherited field: {value}"
  );
}

/* inherited fields */

// all_fields on a subtype instance includes fields declared on parent schemas
#[test]
fn serialize_subtype_should_include_inherited_fields() {
  // Textbook extends Book. Book declares "title: string", "author: Author"
  let (db, project, file) = load_local_vault(file!(), COMPUTED_VAULT_QUERY, "textbook_one.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate textbook");
  let value = serialize_value(&db, project, obj);
  assert_eq!(
    value["fields"]["title"], "Textbook One",
    "inherited field 'title' should be present: {value}"
  );
  assert!(
    !value["fields"]["author"].is_null(),
    "inherited field 'author' should be present: {value}"
  );
  assert_eq!(
    value["fields"]["edition"], 2.0,
    "own field 'edition' should be present: {value}"
  );
}

// Full build simulation terminates for all resources in the vault
#[test]
fn serialize_all_cvq_resources_should_terminate_and_cover_all_files() {
  let (db, project, _) = load_local_vault(file!(), COMPUTED_VAULT_QUERY, "alice.td");
  let mut serialized_count = 0;
  for file in project.value(&db).files.clone().values() {
    let Some(symbol) = file_symbol(&db, project, *file).get().value(&db).value else {
      continue;
    };
    let Some(obj) = evaluate_resource(&db, symbol)
      .get()
      .value(&db)
      .value
      .as_ref()
    else {
      continue;
    };
    let _ = serialize_value(&db, project, obj);
    serialized_count += 1;
  }
  assert!(
    serialized_count >= 7,
    "should serialize at least 7 resources, got {serialized_count}"
  );
}

/* fref serialization */

// fref fields serialize as $ref objects with url and kind
#[test]
fn serialize_fref_field_should_produce_ref_kind_with_url() {
  let (db, project, file) = load_local_vault(file!(), "my_vault", "with_fref.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate resource");
  let value = serialize_value(&db, project, obj);
  assert_eq!(
    value["fields"]["friend"]["$kind"], "ref",
    "friend should be $ref: {value}"
  );
  assert!(
    value["fields"]["friend"]["$ref"]["url"].is_string(),
    "ref should have url: {value}",
  );
}

/* schema-level follow_back */

// Topic has computed articles via follow_back(Article, "topics")
// Article instances have topics: [math]
// Expected: math.articles = [intro, advanced]

const COMPUTED_SCHEMA_FOLLOW_BACK: &str = "fixtures/computed_schema_follow_back";

// Schema-level follow_back finds all instances that reference the schema node
#[test]
fn serialize_schema_level_follow_back_should_find_referencing_instances() {
  let (db, project, file) = load_local_vault(file!(), COMPUTED_SCHEMA_FOLLOW_BACK, "math.td");
  let result = evaluate_resource(
    &db,
    file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should evaluate math topic");
  let value = serialize_value(&db, project, obj);
  let articles = &value["fields"]["articles"];
  assert!(articles.is_array(), "articles should be a list: {value}");
  assert_eq!(
    articles.as_array().unwrap().len(),
    2,
    "Math topic should have 2 articles via follow_back: {value}"
  );
}
