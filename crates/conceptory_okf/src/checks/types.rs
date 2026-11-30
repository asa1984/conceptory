//! Checks frontmatter against the type definitions written as `type: DocumentType` documents
//! (ADR 0024, Define document types as documents).

use std::collections::BTreeMap;

use jsonschema::{Draft, Registry, Validator, error::ValidationErrorKind};
use serde_json::{Value, json};

use crate::{
    bundle::{Bundle, Frontmatter, MarkdownFile},
    diagnostic::Diagnostic,
};

/// The `type` of the documents that define a type
const DOCUMENT_TYPE: &str = "DocumentType";
/// Key of the type value that a `DocumentType` document defines
const DEFINES_KEY: &str = "x-conceptory-defines";
/// Key of the JSON Schema that a `DocumentType` document defines
const SCHEMA_KEY: &str = "x-conceptory-schema";

/// Base URI of a type's schema that has no `$id`. Each type's validator is built separately, so the
/// types can share it
const TYPE_SCHEMA_ID: &str = "urn:conceptory:type";

/// The conventions that every type shares, applied on top of each type's schema
const DOCUMENT_SCHEMA: &str = include_str!("document.schema.json");

/// Keys that conceptory used before following OKF v0.3, and what replaces them (ADR 0023, Follow
/// OKF v0.3)
const RENAMED: &[(&str, &str)] = &[
    (
        "deprecated-by",
        "廃止は `status: deprecated` で表し、置き換える文書を `superseded_by` に書いてください",
    ),
    ("terms", "`x-conceptory-terms` に書いてください"),
    ("vocabulary", "`x-conceptory-vocabulary` に書いてください"),
];

/// A type defined by a `DocumentType` document
struct Definition<'a> {
    file: &'a MarkdownFile,
    schema: &'a Value,
    /// Whether the definition is in the checked OKF bundles rather than built in
    local: bool,
}

/// Checks every concept in `bundles` against the type that its `type` names.
///
/// Types are defined by the `DocumentType` documents in `bundles`, which take precedence over the
/// ones in `builtin`.
pub fn check(bundles: &[Bundle], builtin: &Bundle, out: &mut Vec<Diagnostic>) {
    let Some((registry, document_id)) = registry(out) else {
        return;
    };
    let mut definitions: BTreeMap<&str, Definition<'_>> = builtin
        .concepts()
        .filter_map(|file| definition(file, false))
        .collect();
    let mut local: BTreeMap<&str, &MarkdownFile> = BTreeMap::new();
    for (name, definition) in bundles
        .iter()
        .flat_map(Bundle::concepts)
        .filter_map(|file| definition(file, true))
    {
        if let Some(first) = local.insert(name, definition.file) {
            out.push(Diagnostic::new(
                &definition.file.display,
                definition.file.line_of_key(DEFINES_KEY),
                "type-duplicate",
                format!("type `{name}` は {} でも定義されています", first.display),
            ));
            continue;
        }
        definitions.insert(name, definition);
    }

    let validators: BTreeMap<&str, Option<Validator>> = definitions
        .iter()
        .map(|(name, definition)| (*name, build(name, definition, &registry, &document_id, out)))
        .collect();

    for file in bundles.iter().flat_map(Bundle::concepts) {
        check_file(file, &validators, out);
    }
}

/// Registers the shared schema so that each type's schema can reference it. Returns the registry
/// and the `$id` of the shared schema
fn registry(out: &mut Vec<Diagnostic>) -> Option<(Registry<'static>, String)> {
    let document: Value = serde_json::from_str(DOCUMENT_SCHEMA).ok()?;
    let id = document.get("$id").and_then(Value::as_str)?.to_owned();
    match Registry::new()
        .add(&id, document)
        .and_then(jsonschema::RegistryBuilder::prepare)
    {
        Ok(registry) => Some((registry, id)),
        Err(error) => {
            out.push(Diagnostic::new(
                "conceptory",
                1,
                "type-schema",
                format!("共通のスキーマを登録できません: {error}"),
            ));
            None
        },
    }
}

/// Reads the type that `file` defines, if it is a `DocumentType` document. A document whose
/// definition is incomplete is left to the schema of `DocumentType`
fn definition(file: &MarkdownFile, local: bool) -> Option<(&str, Definition<'_>)> {
    if file.doc_type() != Some(DOCUMENT_TYPE) {
        return None;
    }
    let name = file.str_field(DEFINES_KEY)?;
    let schema = file.field(SCHEMA_KEY)?;
    Some((name, Definition {
        file,
        schema,
        local,
    }))
}

/// Builds the validator of a type: its own schema, the shared schema, and `type` fixed to its
/// name. Keys that neither defines are rejected, except extension keys of other producers.
///
/// A schema that cannot be built is reported on the defining document, unless it is built in, and
/// its type is left without a validator.
fn build(
    name: &str,
    definition: &Definition<'_>,
    registry: &Registry<'_>,
    document_id: &str,
    out: &mut Vec<Diagnostic>,
) -> Option<Validator> {
    // Give the type's schema a base URI of its own, so that references such as `#/$defs/...` in it
    // resolve within it rather than within the wrapper
    let mut own = definition.schema.clone();
    if let Value::Object(object) = &mut own {
        object
            .entry("$id")
            .or_insert_with(|| Value::from(TYPE_SCHEMA_ID));
    }
    let schema = json!({
        "allOf": [{ "$ref": document_id }, own],
        "properties": { "type": { "const": name } },
        "patternProperties": { "^x-(?!conceptory-)": true },
        "unevaluatedProperties": false,
    });
    let result = jsonschema::options()
        .with_draft(Draft::Draft202012)
        .should_validate_formats(true)
        .with_registry(registry)
        .build(&schema);
    match result {
        Ok(validator) => Some(validator),
        Err(error) => {
            if definition.local {
                out.push(Diagnostic::new(
                    &definition.file.display,
                    definition.file.line_of_key(SCHEMA_KEY),
                    "type-schema",
                    format!("type `{name}` のスキーマを構築できません: {error}"),
                ));
            }
            None
        },
    }
}

fn check_file(
    file: &MarkdownFile,
    validators: &BTreeMap<&str, Option<Validator>>,
    out: &mut Vec<Diagnostic>,
) {
    let Frontmatter::Parsed(value) = &file.frontmatter else {
        return;
    };
    let renamed: Vec<&str> = RENAMED
        .iter()
        .filter(|(key, _)| file.field(key).is_some())
        .map(|(key, replacement)| {
            out.push(Diagnostic::new(
                &file.display,
                file.line_of_key(key),
                "renamed-key",
                format!("`{key}` は使いません。{replacement}"),
            ));
            *key
        })
        .collect();
    let Some(doc_type) = file.doc_type() else {
        return;
    };
    let Some(validator) = validators.get(doc_type) else {
        out.push(Diagnostic::new(
            &file.display,
            1,
            "unknown-type",
            format!(
                "`type: {doc_type}` を定義する文書（`type: DocumentType` で \
                 `x-conceptory-defines: {doc_type}` の文書）がありません"
            ),
        ));
        return;
    };
    // The definition itself is broken, which is reported on the defining document
    let Some(validator) = validator else {
        return;
    };
    // When the shared schema referenced via allOf is violated, the properties it evaluated are
    // also reported as unevaluated. Skip these secondary errors when there are others
    let errors: Vec<_> = validator.iter_errors(value).collect();
    let is_secondary = |error: &jsonschema::ValidationError<'_>| {
        matches!(
            error.kind(),
            ValidationErrorKind::UnevaluatedProperties { .. }
        )
    };
    let has_primary = errors.iter().any(|error| !is_secondary(error));
    for error in &errors {
        // Renamed keys were already reported more clearly as renamed-key
        let path = error.instance_path().to_string();
        if renamed.iter().any(|key| path == format!("/{key}"))
            || (has_primary && is_secondary(error))
        {
            continue;
        }
        let location = if path.is_empty() {
            "frontmatter".to_string()
        } else {
            format!("frontmatter{path}")
        };
        out.push(Diagnostic::new(
            &file.display,
            1,
            "schema",
            format!("{location}: {error}"),
        ));
    }
}
