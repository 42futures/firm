//! The same source-only workspace checks run natively and in real browsers.

use firm_core::{
    EntityId, FieldId, FieldValue,
    graph::{EntityGraph, Query, QueryResult},
};
use firm_lang::{
    parser::{dsl::parse_source, query::parse_query},
    workspace::{Workspace, WorkspaceError},
};

const SCHEMA: &str = r#"
schema person {
    field { name = "name" type = "string" required = true }
    field { name = "friend" type = "reference" required = false }
}
"#;

fn add_source(workspace: &mut Workspace, path: &str, content: &str) {
    let parsed = parse_source(content.to_owned(), Some(path.into())).unwrap();
    assert!(!parsed.has_error());
    workspace.add_parsed_source(parsed);
}

fn builds_and_queries_supplied_sources() {
    let mut workspace = Workspace::new();
    add_source(&mut workspace, "schemas/person.firm", SCHEMA);
    add_source(
        &mut workspace,
        "people/alice.firm",
        r#"person alice { name = "Alice Æøå 🦀" friend = person.bob }"#,
    );
    add_source(
        &mut workspace,
        "people/bob.firm",
        r#"person bob { name = "Bob" }"#,
    );
    let built = workspace.build().unwrap();
    assert_eq!(built.schemas.len(), 1);
    assert_eq!(built.entities.len(), 2);

    let mut graph = EntityGraph::new();
    graph.add_entities(built.entities).unwrap();
    graph.build();
    let alice = graph.get_entity(&EntityId::new("person.alice")).unwrap();
    assert_eq!(
        alice.get_field(&FieldId::new("name")),
        Some(&FieldValue::String("Alice Æøå 🦀".into()))
    );
    let related = graph.get_related(&alice.id, None).unwrap();
    assert_eq!(related.len(), 1);
    assert_eq!(related[0].id, EntityId::new("person.bob"));

    let query = Query::try_from(parse_query("from person").unwrap()).unwrap();
    let QueryResult::Entities(entities) = query.execute(&graph).unwrap() else {
        panic!("Expected entity results");
    };
    assert_eq!(entities.len(), 2);
}

fn reports_missing_schema() {
    let mut workspace = Workspace::new();
    add_source(
        &mut workspace,
        "people/alice.firm",
        r#"person alice { name = "Alice" }"#,
    );
    assert!(matches!(
        workspace.build(),
        Err(WorkspaceError::MissingSchemaError(..))
    ));
}

fn reports_invalid_source() {
    let parsed = parse_source("person alice { name = ".into(), Some("broken.firm".into())).unwrap();
    assert!(parsed.has_error());
}

/// Runs source-only checks without filesystem access or a WASI runtime.
#[unsafe(no_mangle)]
pub extern "C" fn run_workspace_checks() -> u32 {
    builds_and_queries_supplied_sources();
    reports_missing_schema();
    reports_invalid_source();
    3
}

#[cfg(test)]
mod tests {
    #[test]
    fn supplied_sources() {
        super::builds_and_queries_supplied_sources();
    }

    #[test]
    fn missing_schema() {
        super::reports_missing_schema();
    }

    #[test]
    fn invalid_source() {
        super::reports_invalid_source();
    }
}
