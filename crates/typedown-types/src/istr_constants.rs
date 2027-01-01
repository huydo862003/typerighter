//! Pre-interned constant strings for `IStr`

use std::cell::Cell;

use lasso::Spur;

use crate::istr::{IStr, interner};

macro_rules! preinterned {
  ($name:ident, $value:expr) => {
    #[inline]
    pub fn $name() -> Self {
      thread_local! { static S: Cell<Option<Spur>> = const { Cell::new(None) }; }
      S.with(|cell| match cell.get() {
        Some(key) => IStr::Interned(key),
        None => {
          let key = interner().get_or_intern($value);
          cell.set(Some(key));
          IStr::Interned(key)
        }
      })
    }
  };
}

impl IStr {
  preinterned!(constant_builtin_label, "_label");
  preinterned!(constant_builtin_icon, "_icon");
  preinterned!(constant_builtin_meta, "_meta");
  preinterned!(constant_builtin_ssg, "_ssg");
  preinterned!(constant_builtin_extends, "_extends");
  preinterned!(constant_builtin_type, "_type");
  preinterned!(constant_builtin_imports, "_imports");
  preinterned!(constant_fref, "fref");
  preinterned!(constant_name, "name");
  preinterned!(constant_title, "title");
  preinterned!(constant_description, "description");
  preinterned!(constant_summary, "summary");
  preinterned!(constant_image, "image");
  preinterned!(constant_lang, "lang");
  preinterned!(constant_format, "format");
  preinterned!(constant_result, "result");
  preinterned!(constant_where, "where");
  preinterned!(constant_properties, "properties");
  preinterned!(constant_to_list, "to_list");
  preinterned!(constant_first, "first");
  preinterned!(constant_count, "count");
  preinterned!(constant_contains, "contains");
  preinterned!(constant_filter, "filter");
  preinterned!(constant_follow, "follow");
  preinterned!(constant_follow_back, "follow_back");
  preinterned!(constant_from_nodes, "from_nodes");
  preinterned!(constant_from_node, "from_node");
  preinterned!(constant_show_in_sidebar, "show_in_sidebar");
  preinterned!(constant_show_in_search, "show_in_search");
  preinterned!(constant_crawlable, "crawlable");
  preinterned!(constant_to_string, "to_string");
  preinterned!(constant_protocol_index, "[[index]]");
  preinterned!(constant_protocol_call, "[[call]]");
  preinterned!(constant_type, "type");
  preinterned!(constant_default, "default");
  preinterned!(constant_computed, "computed");
  preinterned!(constant_root_dir, "root_dir");
  preinterned!(constant_link, "link");
  preinterned!(constant_icon, "icon");
  preinterned!(constant_origin, "origin");
  preinterned!(constant_base_path, "base_path");
  preinterned!(constant_author, "author");
  preinterned!(constant_license, "license");
  preinterned!(constant_public_dir, "public_dir");
  preinterned!(constant_nav, "nav");
  preinterned!(constant_slots, "slots");
  preinterned!(constant_components, "components");
  preinterned!(constant_layout, "layout");
  preinterned!(constant_version, "version");
  preinterned!(constant_vault, "vault");
  preinterned!(constant_repo, "repo");
  preinterned!(constant_url, "url");
  preinterned!(constant_root, "root");
  preinterned!(constant_theme, "theme");
  preinterned!(constant_site, "site");
  preinterned!(constant_config, "config");
  preinterned!(constant_format_pdf, "pdf");
  preinterned!(constant_format_svg, "svg");
  preinterned!(constant_format_png, "png");
  preinterned!(constant_format_jpg, "jpg");
  preinterned!(constant_format_webp, "webp");
  preinterned!(constant_format_unknown, "unknown");
  preinterned!(constant_node_set, "node_set");
  preinterned!(constant_empty, "");
  preinterned!(constant_triple_dash, "---");
  preinterned!(constant_dash, "-");
  preinterned!(constant_arrow, "->");
  preinterned!(constant_pipe, "|");
  preinterned!(constant_gt, ">");
  preinterned!(constant_hash, "#");
  preinterned!(constant_dot, ".");
  preinterned!(constant_triple_eq, "===");
  preinterned!(constant_triple_colon, ":::");
  preinterned!(constant_caret, "^");
  preinterned!(constant_bang, "!");
  preinterned!(constant_tilde, "~");
  preinterned!(constant_double_amp, "&&");
  preinterned!(constant_double_pipe, "||");
  preinterned!(constant_bang_eq, "!=");
  preinterned!(constant_lt, "<");
  preinterned!(constant_lt_eq, "<=");
  preinterned!(constant_gt_eq, ">=");
  preinterned!(constant_slash, "/");
  preinterned!(constant_percent, "%");
  preinterned!(constant_double_star, "**");
  preinterned!(constant_triple_star, "***");
  preinterned!(constant_double_tilde, "~~");
  preinterned!(constant_colon, ":");
  preinterned!(constant_question, "?");
  preinterned!(constant_kw_true, "true");
  preinterned!(constant_kw_false, "false");
  preinterned!(constant_kw_null, "null");
  preinterned!(constant_kw_undefined, "undefined");
  preinterned!(constant_kw_nan, "NaN");
  preinterned!(constant_kw_infinity, "Infinity");
  preinterned!(constant_kw_self, "self");
  preinterned!(constant_star, "*");
  preinterned!(constant_plus, "+");
  preinterned!(constant_underscore, "_");
  preinterned!(constant_double_eq, "==");
  preinterned!(constant_double_percent, "%%");
  preinterned!(constant_schema, "schema");
  preinterned!(constant_string, "string");
  preinterned!(constant_number, "number");
  preinterned!(constant_boolean, "boolean");
  preinterned!(constant_date, "date");
  preinterned!(constant_datetime, "datetime");
  preinterned!(constant_time, "time");
  preinterned!(constant_list, "list");
  preinterned!(constant_dict, "dict");
  preinterned!(constant_math, "math");
  preinterned!(constant_component, "component");
  preinterned!(constant_not_found, "not_found");
  preinterned!(constant_closure, "<closure>");
  preinterned!(constant_schema_property, "SchemaProperty");
  preinterned!(constant_schema_prop, "schema_prop");
  preinterned!(constant_obj, "obj");
}
