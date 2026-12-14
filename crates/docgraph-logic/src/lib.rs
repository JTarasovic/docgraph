//! Restricted, process-isolated Datalog adapter.
//!
//! The public language is deliberately smaller than Souffle. This crate owns
//! declarations, SQLite input directives, the output relation, and the child
//! process. The engine is distributed as an opaque companion executable.

use docgraph_core::{
    ArgumentMode, DerivedExternalEntity, ExternalFreshness, GraphIndex, GraphNode,
    NamedQueryConfig, PropertyConfig, PropertyType, QueryArgumentConfig, QueryValueType,
    RelationOrigin, RepositoryConfig, ScalarType,
};
use rusqlite::types::Value as SqlValue;
use rusqlite::{Connection, params_from_iter};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use toml_edit::Value;

const QUERY_TIMEOUT: Duration = Duration::from_secs(5);
const RUNTIME_OVERRIDE: &str = "DOCGRAPH_LOGIC_RUNTIME";
const RESULT_RELATION: &str = "__docgraph_result";
const VALIDATION_RELATION: &str = "__docgraph_validation";
const BUILTINS: &[Builtin] = &[
    Builtin::new("entity", &[EngineType::Symbol], &["id"], &["entity"]),
    Builtin::new(
        "entity_type",
        &[EngineType::Symbol, EngineType::Symbol],
        &["id", "type"],
        &["entity", "string"],
    ),
    Builtin::new(
        "entity_state",
        &[EngineType::Symbol, EngineType::Symbol],
        &["id", "state"],
        &["entity", "string"],
    ),
    Builtin::new(
        "relation",
        &[EngineType::Symbol, EngineType::Symbol, EngineType::Symbol],
        &["source", "predicate", "target"],
        &["reference", "string", "reference"],
    ),
    Builtin::property(
        "entity_property_string",
        &PROPERTY_SYMBOL_TYPES,
        &["entity", "string", "string"],
    ),
    Builtin::property(
        "entity_property_integer",
        &PROPERTY_NUMBER_TYPES,
        &["entity", "string", "integer"],
    ),
    Builtin::property(
        "entity_property_float",
        &PROPERTY_FLOAT_TYPES,
        &["entity", "string", "float"],
    ),
    Builtin::property(
        "entity_property_boolean",
        &PROPERTY_NUMBER_TYPES,
        &["entity", "string", "boolean"],
    ),
    Builtin::property(
        "entity_property_datetime",
        &PROPERTY_SYMBOL_TYPES,
        &["entity", "string", "datetime"],
    ),
    Builtin::relation_property(
        "relation_property_string",
        &RELATION_PROPERTY_SYMBOL_TYPES,
        &["reference", "string", "reference", "string", "string"],
    ),
    Builtin::relation_property(
        "relation_property_integer",
        &RELATION_PROPERTY_NUMBER_TYPES,
        &["reference", "string", "reference", "string", "integer"],
    ),
    Builtin::relation_property(
        "relation_property_float",
        &RELATION_PROPERTY_FLOAT_TYPES,
        &["reference", "string", "reference", "string", "float"],
    ),
    Builtin::relation_property(
        "relation_property_boolean",
        &RELATION_PROPERTY_NUMBER_TYPES,
        &["reference", "string", "reference", "string", "boolean"],
    ),
    Builtin::new(
        "relation_property_datetime",
        &RELATION_PROPERTY_SYMBOL_TYPES,
        &["source", "predicate", "target", "key", "value"],
        &["reference", "string", "reference", "string", "datetime"],
    ),
    Builtin::new(
        "section",
        &[EngineType::Symbol, EngineType::Symbol, EngineType::Symbol],
        &["id", "document", "heading"],
        &["section", "document", "string"],
    ),
    Builtin::new("document", &[EngineType::Symbol], &["path"], &["document"]),
    Builtin::new(
        "external_entity",
        &[EngineType::Symbol],
        &["id"],
        &["entity"],
    ),
    Builtin::new(
        "external_entity_provider",
        &[EngineType::Symbol, EngineType::Symbol],
        &["id", "provider"],
        &["entity", "string"],
    ),
    Builtin::new(
        "external_entity_kind",
        &[EngineType::Symbol, EngineType::Symbol],
        &["id", "kind"],
        &["entity", "string"],
    ),
    Builtin::new(
        "external_entity_state",
        &[EngineType::Symbol, EngineType::Symbol],
        &["id", "state"],
        &["entity", "string"],
    ),
    Builtin::new(
        "external_entity_title",
        &[EngineType::Symbol, EngineType::Symbol],
        &["id", "title"],
        &["entity", "string"],
    ),
    Builtin::new(
        "external_entity_url",
        &[EngineType::Symbol, EngineType::Symbol],
        &["id", "url"],
        &["entity", "string"],
    ),
    Builtin::new(
        "external_entity_freshness",
        &[EngineType::Symbol, EngineType::Symbol],
        &["id", "freshness"],
        &["entity", "string"],
    ),
    Builtin::new(
        "external_entity_attribute",
        &[EngineType::Symbol, EngineType::Symbol, EngineType::Symbol],
        &["id", "key", "value"],
        &["entity", "string", "string"],
    ),
];

const PROPERTY_SYMBOL_TYPES: [EngineType; 3] =
    [EngineType::Symbol, EngineType::Symbol, EngineType::Symbol];
const PROPERTY_NUMBER_TYPES: [EngineType; 3] =
    [EngineType::Symbol, EngineType::Symbol, EngineType::Number];
const PROPERTY_FLOAT_TYPES: [EngineType; 3] =
    [EngineType::Symbol, EngineType::Symbol, EngineType::Float];
const RELATION_PROPERTY_SYMBOL_TYPES: [EngineType; 5] = [
    EngineType::Symbol,
    EngineType::Symbol,
    EngineType::Symbol,
    EngineType::Symbol,
    EngineType::Symbol,
];
const RELATION_PROPERTY_NUMBER_TYPES: [EngineType; 5] = [
    EngineType::Symbol,
    EngineType::Symbol,
    EngineType::Symbol,
    EngineType::Symbol,
    EngineType::Number,
];
const RELATION_PROPERTY_FLOAT_TYPES: [EngineType; 5] = [
    EngineType::Symbol,
    EngineType::Symbol,
    EngineType::Symbol,
    EngineType::Symbol,
    EngineType::Float,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EngineType {
    Symbol,
    Number,
    Float,
}

struct Builtin {
    name: &'static str,
    types: &'static [EngineType],
    arguments: &'static [&'static str],
    value_shapes: &'static [&'static str],
}

impl Builtin {
    const fn new(
        name: &'static str,
        types: &'static [EngineType],
        arguments: &'static [&'static str],
        value_shapes: &'static [&'static str],
    ) -> Self {
        Self {
            name,
            types,
            arguments,
            value_shapes,
        }
    }

    const fn property(
        name: &'static str,
        types: &'static [EngineType],
        value_shapes: &'static [&'static str],
    ) -> Self {
        Self::new(name, types, &["id", "key", "value"], value_shapes)
    }

    const fn relation_property(
        name: &'static str,
        types: &'static [EngineType],
        value_shapes: &'static [&'static str],
    ) -> Self {
        Self::new(
            name,
            types,
            &["source", "predicate", "target", "key", "value"],
            value_shapes,
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BuiltinPredicate {
    pub name: &'static str,
    pub arguments: &'static [&'static str],
    pub value_shapes: &'static [&'static str],
}

pub fn builtin_predicates() -> impl ExactSizeIterator<Item = BuiltinPredicate> {
    BUILTINS.iter().map(|builtin| BuiltinPredicate {
        name: builtin.name,
        arguments: builtin.arguments,
        value_shapes: builtin.value_shapes,
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogicModule {
    source: String,
    predicates: BTreeMap<String, usize>,
}

impl LogicModule {
    pub fn parse(source: &str) -> Result<Self, LogicError> {
        let structural = mask_strings_and_comments(source)?;
        reject_unsupported(&structural)?;
        let mut predicates = BTreeMap::new();
        let mut calls = Vec::new();
        for clause in clauses(&structural)? {
            let (head, body) = clause.split_once(":-").ok_or_else(|| {
                LogicError::InvalidRule(format!(
                    "each clause must contain a rule body; {} has none",
                    quote_clause(clause)
                ))
            })?;
            let (name, arity) = predicate_call(head.trim())?.ok_or_else(|| {
                LogicError::InvalidRule(
                    "each rule must begin with a named predicate head".to_owned(),
                )
            })?;
            if BUILTINS.iter().any(|builtin| builtin.name == name)
                || matches!(name.as_str(), RESULT_RELATION | VALIDATION_RELATION)
            {
                return Err(LogicError::ReservedPredicate(name));
            }
            if let Some(previous) = predicates.insert(name.clone(), arity)
                && previous != arity
            {
                return Err(LogicError::ArityMismatch {
                    predicate: name,
                    expected: previous,
                    found: arity,
                });
            }
            calls.push((name, arity));
            calls.extend(predicate_calls(body)?);
        }
        if !source.trim().is_empty() && predicates.is_empty() {
            return Err(LogicError::InvalidRule(
                "logic.dl contains no rule definitions".to_owned(),
            ));
        }
        for (name, arity) in calls {
            let expected = predicates
                .get(&name)
                .copied()
                .or_else(|| builtin_arity(&name))
                .ok_or_else(|| LogicError::UnknownPredicate(name.clone()))?;
            if expected != arity {
                return Err(LogicError::ArityMismatch {
                    predicate: name,
                    expected,
                    found: arity,
                });
            }
        }
        Ok(Self {
            source: source.to_owned(),
            predicates,
        })
    }

    pub fn predicate_arity(&self, name: &str) -> Option<usize> {
        self.predicates
            .get(name)
            .copied()
            .or_else(|| builtin_arity(name))
    }

    pub fn validate_queries(
        &self,
        queries: &BTreeMap<String, NamedQueryConfig>,
    ) -> Result<(), LogicError> {
        for (name, query) in queries {
            let arity = self.predicate_arity(&query.predicate).ok_or_else(|| {
                LogicError::QueryPredicateMissing {
                    query: name.clone(),
                    predicate: query.predicate.clone(),
                }
            })?;
            if arity != query.arguments.len() {
                return Err(LogicError::QueryArityMismatch {
                    query: name.clone(),
                    predicate: query.predicate.clone(),
                    expected: arity,
                    found: query.arguments.len(),
                });
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum QueryValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Datetime(String),
    Entity(String),
    Section(String),
}
impl QueryValue {
    fn value_type(&self) -> QueryValueType {
        match self {
            Self::String(_) => QueryValueType::String,
            Self::Integer(_) => QueryValueType::Integer,
            Self::Float(_) => QueryValueType::Float,
            Self::Boolean(_) => QueryValueType::Boolean,
            Self::Datetime(_) => QueryValueType::Datetime,
            Self::Entity(_) => QueryValueType::Entity,
            Self::Section(_) => QueryValueType::Section,
        }
    }
    fn souffle_literal(&self) -> String {
        match self {
            Self::String(value)
            | Self::Datetime(value)
            | Self::Entity(value)
            | Self::Section(value) => quote(value),
            Self::Integer(value) => value.to_string(),
            Self::Float(value) => value.to_string(),
            Self::Boolean(value) => {
                if *value {
                    "1".to_owned()
                } else {
                    "0".to_owned()
                }
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueryColumn {
    pub name: String,
    pub value_type: QueryValueType,
}
#[derive(Clone, Debug, PartialEq)]
pub struct QueryResult {
    pub query: String,
    pub columns: Vec<QueryColumn>,
    pub rows: Vec<BTreeMap<String, QueryValue>>,
}
pub struct QueryEngine<'a> {
    config: &'a RepositoryConfig,
    graph: &'a GraphIndex,
    logic: LogicModule,
    predicate_types: BTreeMap<String, Vec<EngineType>>,
    external: &'a [DerivedExternalEntity],
}

impl<'a> QueryEngine<'a> {
    pub fn new(config: &'a RepositoryConfig, graph: &'a GraphIndex) -> Result<Self, QueryError> {
        Self::new_with_external(config, graph, &[])
    }

    pub fn new_with_external(
        config: &'a RepositoryConfig,
        graph: &'a GraphIndex,
        external: &'a [DerivedExternalEntity],
    ) -> Result<Self, QueryError> {
        let logic = LogicModule::parse(config.logic.as_deref().unwrap_or_default())?;
        logic.validate_queries(&config.queries)?;
        let predicate_types = infer_predicate_types(&logic, &config.queries)?;
        Ok(Self {
            config,
            graph,
            logic,
            predicate_types,
            external,
        })
    }

    pub fn execute(
        &self,
        name: &str,
        inputs: BTreeMap<String, QueryValue>,
    ) -> Result<QueryResult, QueryError> {
        let query = self
            .config
            .queries
            .get(name)
            .ok_or_else(|| QueryError::UnknownQuery(name.to_owned()))?;
        let expected: BTreeSet<_> = query
            .arguments
            .iter()
            .filter(|argument| argument.mode == ArgumentMode::Input)
            .map(|argument| argument.name.as_str())
            .collect();
        let actual: BTreeSet<_> = inputs.keys().map(String::as_str).collect();
        if expected != actual {
            return Err(QueryError::InputBinding {
                expected: expected.into_iter().map(str::to_owned).collect(),
                found: actual.into_iter().map(str::to_owned).collect(),
            });
        }
        for argument in query
            .arguments
            .iter()
            .filter(|argument| argument.mode == ArgumentMode::Input)
        {
            let value = inputs
                .get(&argument.name)
                .expect("input names were compared above");
            if value.value_type() != argument.value_type || !self.reference_value_exists(value) {
                return Err(QueryError::InputType {
                    argument: argument.name.clone(),
                    expected: argument.value_type,
                });
            }
        }
        let outputs: Vec<_> = query
            .arguments
            .iter()
            .filter(|argument| argument.mode == ArgumentMode::Output)
            .collect();
        let scratch = Scratch::new()?;
        self.write_sqlite_input(&scratch.database)?;
        fs::write(
            &scratch.program,
            self.program(query, &inputs, &outputs, &scratch.database),
        )
        .map_err(|error| QueryError::Io {
            path: scratch.program.clone(),
            error,
        })?;
        run_souffle(&scratch.program, &scratch.output)?;
        self.decode_output(name, &scratch.database, &outputs)
    }

    pub fn validate(&self) -> Result<(), QueryError> {
        let scratch = Scratch::new()?;
        self.write_sqlite_input(&scratch.database)?;
        fs::write(&scratch.program, self.validation_program(&scratch.database)).map_err(
            |error| QueryError::Io {
                path: scratch.program.clone(),
                error,
            },
        )?;
        run_souffle(&scratch.program, &scratch.output)
    }

    fn program(
        &self,
        query: &NamedQueryConfig,
        inputs: &BTreeMap<String, QueryValue>,
        outputs: &[&QueryArgumentConfig],
        database: &Path,
    ) -> String {
        let mut declarations = builtin_declarations();
        for (name, types) in &self.predicate_types {
            declarations.push(declaration(name, types));
        }
        let result_types: Vec<_> = outputs
            .iter()
            .map(|argument| souffle_type(argument.value_type))
            .collect();
        declarations.push(declaration(RESULT_RELATION, &result_types));
        let database = sqlite_database_uri(database);
        for builtin in BUILTINS {
            declarations.push(format!(
                ".input {}(IO=sqlite, dbname={})",
                builtin.name,
                quote(&database)
            ));
        }
        let arguments = query
            .arguments
            .iter()
            .enumerate()
            .map(|(index, argument)| match argument.mode {
                ArgumentMode::Input => inputs[&argument.name].souffle_literal(),
                ArgumentMode::Output => format!("docgraph_value_{index}"),
            })
            .collect::<Vec<_>>()
            .join(", ");
        let output_names = query
            .arguments
            .iter()
            .enumerate()
            .filter(|(_, argument)| argument.mode == ArgumentMode::Output)
            .map(|(index, _)| format!("docgraph_value_{index}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{}\n{}\n{RESULT_RELATION}({output_names}) :- {}({arguments}).\n.output {RESULT_RELATION}(IO=sqlite, dbname={})\n",
            declarations.join("\n"),
            self.logic.source,
            query.predicate,
            quote(&database)
        )
    }

    fn validation_program(&self, database: &Path) -> String {
        let mut declarations = builtin_declarations();
        for (name, types) in &self.predicate_types {
            declarations.push(declaration(name, types));
        }
        declarations.push(declaration(VALIDATION_RELATION, &[EngineType::Symbol]));
        let database = sqlite_database_uri(database);
        for builtin in BUILTINS {
            declarations.push(format!(
                ".input {}(IO=sqlite, dbname={})",
                builtin.name,
                quote(&database)
            ));
        }
        format!(
            "{}\n{}\n{VALIDATION_RELATION}(\"ok\").\n.output {VALIDATION_RELATION}(IO=sqlite, dbname={})\n",
            declarations.join("\n"),
            self.logic.source,
            quote(&database)
        )
    }

    fn write_sqlite_input(&self, path: &Path) -> Result<(), QueryError> {
        let mut connection =
            Connection::open(path).map_err(|error| QueryError::Execution(error.to_string()))?;
        let transaction = connection
            .transaction()
            .map_err(|error| QueryError::Execution(error.to_string()))?;
        let facts = self.builtin_facts();
        for builtin in BUILTINS {
            let columns = builtin
                .types
                .iter()
                .enumerate()
                .map(|(index, kind)| format!("c{index} {} NOT NULL", sqlite_type(*kind)))
                .collect::<Vec<_>>()
                .join(", ");
            transaction
                .execute_batch(&format!(
                    "CREATE TABLE _{} ({columns}); CREATE VIEW {} AS SELECT * FROM _{};",
                    builtin.name, builtin.name, builtin.name
                ))
                .map_err(|error| QueryError::Execution(error.to_string()))?;
            let placeholders = (1..=builtin.types.len())
                .map(|index| format!("?{index}"))
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!("INSERT INTO _{} VALUES ({placeholders})", builtin.name);
            for row in &facts[builtin.name] {
                transaction
                    .execute(&sql, params_from_iter(row))
                    .map_err(|error| QueryError::Execution(error.to_string()))?;
            }
        }
        transaction
            .commit()
            .map_err(|error| QueryError::Execution(error.to_string()))
    }

    fn decode_output(
        &self,
        query: &str,
        path: &Path,
        outputs: &[&QueryArgumentConfig],
    ) -> Result<QueryResult, QueryError> {
        let connection =
            Connection::open(path).map_err(|error| QueryError::Execution(error.to_string()))?;
        let mut statement = connection
            .prepare(&format!("SELECT * FROM {RESULT_RELATION}"))
            .map_err(|error| QueryError::Execution(error.to_string()))?;
        if statement.column_count() != outputs.len() {
            return Err(QueryError::OutputArity {
                expected: outputs.len(),
                found: statement.column_count(),
            });
        }
        let mut rows = Vec::new();
        let mut sqlite_rows = statement
            .query([])
            .map_err(|error| QueryError::Execution(error.to_string()))?;
        while let Some(sqlite_row) = sqlite_rows
            .next()
            .map_err(|error| QueryError::Execution(error.to_string()))?
        {
            let mut row = BTreeMap::new();
            for (index, argument) in outputs.iter().enumerate() {
                let value = self
                    .output_value(sqlite_row, index, argument.value_type)
                    .ok_or_else(|| QueryError::OutputType {
                        argument: argument.name.clone(),
                        expected: argument.value_type,
                    })?;
                row.insert(argument.name.clone(), value);
            }
            rows.push(row);
        }
        Ok(QueryResult {
            query: query.to_owned(),
            columns: outputs
                .iter()
                .map(|argument| QueryColumn {
                    name: argument.name.clone(),
                    value_type: argument.value_type,
                })
                .collect(),
            rows,
        })
    }

    fn reference_value_exists(&self, value: &QueryValue) -> bool {
        match value {
            QueryValue::Entity(id) => self.entity_exists(id),
            QueryValue::Section(id) => section_exists(self.graph, id),
            QueryValue::Datetime(value) => datetime_is_valid(value),
            _ => true,
        }
    }
    fn output_value(
        &self,
        row: &rusqlite::Row<'_>,
        index: usize,
        value_type: QueryValueType,
    ) -> Option<QueryValue> {
        match value_type {
            QueryValueType::String => row.get(index).ok().map(QueryValue::String),
            QueryValueType::Integer => row.get(index).ok().map(QueryValue::Integer),
            QueryValueType::Float => row
                .get::<_, i64>(index)
                .ok()
                .map(|bits| QueryValue::Float(f64::from_bits(bits as u64))),
            QueryValueType::Boolean => match row.get::<_, i64>(index).ok()? {
                0 => Some(QueryValue::Boolean(false)),
                1 => Some(QueryValue::Boolean(true)),
                _ => None,
            },
            QueryValueType::Datetime => row
                .get::<_, String>(index)
                .ok()
                .filter(|value| datetime_is_valid(value))
                .map(QueryValue::Datetime),
            QueryValueType::Entity => row.get::<_, String>(index).ok().and_then(|value| {
                self.entity_exists(&value)
                    .then_some(QueryValue::Entity(value))
            }),
            QueryValueType::Section => {
                let value = row.get::<_, String>(index).ok()?;
                section_exists(self.graph, &value).then_some(QueryValue::Section(value))
            }
        }
    }
    fn builtin_facts(&self) -> HashMap<&'static str, Vec<Vec<SqlValue>>> {
        let mut facts: HashMap<&str, Vec<Vec<SqlValue>>> = BUILTINS
            .iter()
            .map(|builtin| (builtin.name, Vec::new()))
            .collect();
        for (index, document) in self.graph.documents.iter().enumerate() {
            facts.get_mut("document").unwrap().push(vec![SqlValue::Text(
                document.path.to_string_lossy().into_owned(),
            )]);
            if let Some(id) = &document.entity {
                facts
                    .get_mut("entity")
                    .unwrap()
                    .push(vec![SqlValue::Text(id.clone())]);
            }
            for entity in self
                .graph
                .entities
                .iter()
                .filter(|entity| entity.document == index)
            {
                facts.get_mut("entity_type").unwrap().push(vec![
                    SqlValue::Text(entity.id.clone()),
                    SqlValue::Text(entity.entity_type.clone()),
                ]);
                if let Some(state) = &entity.state {
                    facts.get_mut("entity_state").unwrap().push(vec![
                        SqlValue::Text(entity.id.clone()),
                        SqlValue::Text(state.clone()),
                    ]);
                }
                if let Some(schema) = self
                    .config
                    .entities
                    .get(&entity.entity_type)
                    .map(|config| &config.property)
                {
                    add_entity_property_facts(&mut facts, &entity.id, &entity.properties, schema);
                }
            }
        }
        for (index, section) in self.graph.sections.iter().enumerate() {
            if section.id.is_some() {
                let id = node_identity(self.graph, &GraphNode::Section(index))
                    .expect("identified section has identity");
                facts.get_mut("section").unwrap().push(vec![
                    SqlValue::Text(id),
                    SqlValue::Text(
                        self.graph.documents[section.document]
                            .path
                            .to_string_lossy()
                            .into_owned(),
                    ),
                    SqlValue::Text(section.heading.clone()),
                ]);
            }
        }
        for relation in self
            .graph
            .relations
            .iter()
            .filter(|relation| relation.origin == RelationOrigin::Explicit)
        {
            let (Some(source), Some(target)) = (
                node_identity(self.graph, &relation.source),
                node_identity(self.graph, &relation.target),
            ) else {
                continue;
            };
            add_relation_facts(
                &mut facts,
                &source,
                &relation.predicate,
                &target,
                &relation.properties,
                self.config
                    .relations
                    .get(&relation.predicate)
                    .map(|config| &config.property),
            );
            if let Some(inverse) = self
                .config
                .relations
                .get(&relation.predicate)
                .and_then(|config| config.inverse.as_deref())
            {
                add_relation_facts(
                    &mut facts,
                    &target,
                    inverse,
                    &source,
                    &relation.properties,
                    self.config
                        .relations
                        .get(&relation.predicate)
                        .map(|config| &config.property),
                );
            }
        }
        for external in self.external {
            let record = &external.record;
            facts
                .get_mut("external_entity")
                .unwrap()
                .push(vec![SqlValue::Text(record.identity.clone())]);
            for (name, value) in [
                ("external_entity_provider", record.provider.as_str()),
                ("external_entity_kind", record.remote_kind.as_str()),
                ("external_entity_state", record.state.as_str()),
                ("external_entity_title", record.title.as_str()),
                ("external_entity_url", record.url.as_str()),
                (
                    "external_entity_freshness",
                    match external.freshness {
                        ExternalFreshness::Fresh => "fresh",
                        ExternalFreshness::Stale => "stale",
                    },
                ),
            ] {
                facts.get_mut(name).unwrap().push(vec![
                    SqlValue::Text(record.identity.clone()),
                    SqlValue::Text(value.to_owned()),
                ]);
            }
            for (name, value) in &record.attributes {
                facts
                    .get_mut("external_entity_attribute")
                    .unwrap()
                    .push(vec![
                        SqlValue::Text(record.identity.clone()),
                        SqlValue::Text(name.clone()),
                        SqlValue::Text(value.clone()),
                    ]);
            }
        }
        facts
    }

    fn entity_exists(&self, identity: &str) -> bool {
        self.graph
            .entities
            .iter()
            .any(|entity| entity.id == identity)
            || self
                .external
                .iter()
                .any(|entity| entity.record.identity == identity)
    }
}

struct Scratch {
    directory: PathBuf,
    database: PathBuf,
    program: PathBuf,
    output: PathBuf,
}
impl Scratch {
    fn new() -> Result<Self, QueryError> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock before epoch")
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("docgraph-souffle-{}-{nonce}", std::process::id()));
        fs::create_dir_all(directory.join("output")).map_err(|error| QueryError::Io {
            path: directory.clone(),
            error,
        })?;
        Ok(Self {
            database: directory.join("facts.sqlite"),
            program: directory.join("query.dl"),
            output: directory.join("output"),
            directory,
        })
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

fn run_souffle(program: &Path, output: &Path) -> Result<(), QueryError> {
    let (executable, overridden) = runtime_executable()?;
    let mut child = Command::new(&executable)
        .arg("--no-preprocessor")
        .arg("-D")
        .arg(output)
        .arg(program)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| spawn_error(&executable, overridden, &error))?;
    let started = Instant::now();
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| QueryError::Execution(error.to_string()))?
        {
            if status.success() {
                return Ok(());
            }
            let stderr = child
                .stderr
                .take()
                .map(|mut stderr| {
                    use std::io::Read;
                    let mut text = String::new();
                    let _ = stderr.read_to_string(&mut text);
                    text
                })
                .unwrap_or_default();
            return Err(QueryError::Execution(stderr));
        }
        if started.elapsed() >= QUERY_TIMEOUT {
            child
                .kill()
                .map_err(|error| QueryError::Execution(error.to_string()))?;
            let _ = child.wait();
            return Err(QueryError::Timeout);
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// Resolves the runtime and reports whether it came from the override.
fn runtime_executable() -> Result<(PathBuf, bool), QueryError> {
    if let Some(path) = std::env::var_os(RUNTIME_OVERRIDE) {
        if path.is_empty() {
            return Err(QueryError::RuntimeUnavailable);
        }
        return Ok((PathBuf::from(path), true));
    }
    let current = std::env::current_exe().map_err(|error| QueryError::Io {
        path: PathBuf::from("current executable"),
        error,
    })?;
    packaged_runtime(&current)
        .map(|path| (path, false))
        .ok_or(QueryError::RuntimeUnavailable)
}

/// Finds the packaged runtime beside the executable, then one directory up.
///
/// The parent covers installers that put a copy of the CLI in a subdirectory on
/// PATH while the rest of the package stays in the install root: mise on Windows
/// copies each declared binary into `<install>\.mise-bins\`.
fn packaged_runtime(executable: &Path) -> Option<PathBuf> {
    let directory = executable.parent()?;
    std::iter::once(directory)
        .chain(directory.parent())
        .flat_map(|directory| {
            packaged_runtime_names()
                .iter()
                .map(move |name| directory.join(name))
        })
        .find(|candidate| candidate.is_file())
}

/// Names the override when it points at a runtime that does not exist, instead of
/// surfacing a bare operating-system "not found" error.
fn spawn_error(executable: &Path, overridden: bool, error: &std::io::Error) -> QueryError {
    if overridden && error.kind() == std::io::ErrorKind::NotFound {
        QueryError::RuntimeOverrideMissing(executable.to_owned())
    } else {
        QueryError::Execution(error.to_string())
    }
}

fn packaged_runtime_names() -> &'static [&'static str] {
    if cfg!(windows) {
        &["docgraph-logic-runtime", "docgraph-logic-runtime.exe"]
    } else {
        &["docgraph-logic-runtime"]
    }
}

fn sqlite_database_uri(path: &Path) -> String {
    if cfg!(windows) {
        // Souffle treats a drive-letter path as relative because it only recognises
        // slash-prefixed paths. Its SQLite connector accepts file URIs on Windows.
        format!("file:///{}", path.to_string_lossy().replace('\\', "/"))
    } else {
        path.to_string_lossy().into_owned()
    }
}

#[derive(Clone, Debug)]
enum RuleTerm {
    Variable(String),
    Literal(EngineType),
}

struct RuleAtom {
    name: String,
    arguments: Vec<RuleTerm>,
}

fn infer_predicate_types(
    logic: &LogicModule,
    queries: &BTreeMap<String, NamedQueryConfig>,
) -> Result<BTreeMap<String, Vec<EngineType>>, LogicError> {
    let mut inferred: BTreeMap<String, Vec<Option<EngineType>>> = logic
        .predicates
        .iter()
        .map(|(name, arity)| (name.clone(), vec![None; *arity]))
        .collect();
    for query in queries.values() {
        if let Some(slots) = inferred.get_mut(&query.predicate) {
            for (position, argument) in query.arguments.iter().enumerate() {
                merge_predicate_type(
                    &query.predicate,
                    position,
                    &mut slots[position],
                    souffle_type(argument.value_type),
                )?;
            }
        } else if let Some(builtin) = builtin_types(&query.predicate) {
            for (position, argument) in query.arguments.iter().enumerate() {
                if builtin[position] != souffle_type(argument.value_type) {
                    return Err(LogicError::PredicateTypeConflict {
                        predicate: query.predicate.clone(),
                        position,
                    });
                }
            }
        }
    }

    let clauses = rule_clauses(&logic.source);
    loop {
        let mut changed = false;
        for clause in &clauses {
            changed |= infer_clause_types(clause, &mut inferred)?;
        }
        if !changed {
            break;
        }
    }
    Ok(inferred
        .into_iter()
        .map(|(name, slots)| {
            (
                name,
                slots
                    .into_iter()
                    .map(|kind| kind.unwrap_or(EngineType::Symbol))
                    .collect(),
            )
        })
        .collect())
}

fn infer_clause_types(
    clause: &str,
    inferred: &mut BTreeMap<String, Vec<Option<EngineType>>>,
) -> Result<bool, LogicError> {
    let Some(rule_at) = find_outside(clause, ":-") else {
        return Ok(false);
    };
    let mut atoms = Vec::new();
    if let Some(atom) = parse_rule_atom(&clause[..rule_at]) {
        atoms.push(atom);
    }
    let body = &clause[rule_at + 2..];
    let mut comparisons = Vec::new();
    for item in split_top_level(body, ',') {
        let item = item.trim().trim_start_matches('!').trim();
        if let Some(atom) = parse_rule_atom(item) {
            atoms.push(atom);
        } else if let Some((left, right)) = comparison_terms(item) {
            comparisons.push((parse_rule_term(left), parse_rule_term(right)));
        }
    }

    let mut variable_types: BTreeMap<String, Option<EngineType>> = BTreeMap::new();
    let mut occurrences: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
    let mut equalities = Vec::new();
    let mut changed = false;
    for atom in atoms {
        let builtin = builtin_types(&atom.name);
        for (position, term) in atom.arguments.into_iter().enumerate() {
            match term {
                RuleTerm::Variable(variable) if variable != "_" => {
                    let entry = variable_types.entry(variable.clone()).or_default();
                    if let Some(types) = builtin {
                        merge_type(entry, types[position], &atom.name, position)?;
                    } else if let Some(slots) = inferred.get(&atom.name) {
                        if let Some(kind) = slots[position] {
                            merge_type(entry, kind, &atom.name, position)?;
                        }
                        occurrences
                            .entry(variable)
                            .or_default()
                            .push((atom.name.clone(), position));
                    }
                }
                RuleTerm::Literal(kind) => {
                    if let Some(types) = builtin {
                        if types[position] != kind {
                            return Err(LogicError::PredicateTypeConflict {
                                predicate: atom.name.clone(),
                                position,
                            });
                        }
                    } else if let Some(slots) = inferred.get_mut(&atom.name) {
                        changed |=
                            merge_predicate_type(&atom.name, position, &mut slots[position], kind)?;
                    }
                }
                RuleTerm::Variable(_) => {}
            }
        }
    }
    for (left, right) in comparisons {
        match (left, right) {
            (RuleTerm::Variable(left), RuleTerm::Variable(right))
                if left != "_" && right != "_" =>
            {
                equalities.push((left, right));
            }
            (RuleTerm::Variable(variable), RuleTerm::Literal(kind))
            | (RuleTerm::Literal(kind), RuleTerm::Variable(variable))
                if variable != "_" =>
            {
                merge_type(
                    variable_types.entry(variable).or_default(),
                    kind,
                    "comparison",
                    0,
                )?;
            }
            _ => {}
        }
    }
    loop {
        let mut local_change = false;
        for (left, right) in &equalities {
            let left_type = variable_types.get(left).copied().flatten();
            let right_type = variable_types.get(right).copied().flatten();
            if let Some(kind) = left_type {
                local_change |= merge_type(
                    variable_types.entry(right.clone()).or_default(),
                    kind,
                    "comparison",
                    0,
                )?;
            }
            if let Some(kind) = right_type {
                local_change |= merge_type(
                    variable_types.entry(left.clone()).or_default(),
                    kind,
                    "comparison",
                    0,
                )?;
            }
        }
        if !local_change {
            break;
        }
    }
    for (variable, slots) in occurrences {
        let Some(kind) = variable_types.get(&variable).copied().flatten() else {
            continue;
        };
        for (predicate, position) in slots {
            changed |= merge_predicate_type(
                &predicate,
                position,
                &mut inferred.get_mut(&predicate).expect("known predicate")[position],
                kind,
            )?;
        }
    }
    Ok(changed)
}

fn merge_predicate_type(
    predicate: &str,
    position: usize,
    slot: &mut Option<EngineType>,
    kind: EngineType,
) -> Result<bool, LogicError> {
    merge_type(slot, kind, predicate, position)
}

fn merge_type(
    slot: &mut Option<EngineType>,
    kind: EngineType,
    predicate: &str,
    position: usize,
) -> Result<bool, LogicError> {
    match slot {
        Some(previous) if *previous != kind => Err(LogicError::PredicateTypeConflict {
            predicate: predicate.to_owned(),
            position,
        }),
        Some(_) => Ok(false),
        None => {
            *slot = Some(kind);
            Ok(true)
        }
    }
}

fn rule_clauses(source: &str) -> Vec<String> {
    let source = without_line_comments(source);
    let bytes = source.as_bytes();
    let mut clauses = Vec::new();
    let mut start = 0;
    let mut quote = false;
    let mut escaped = false;
    for (index, byte) in bytes.iter().copied().enumerate() {
        if quote {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                quote = false;
            }
        } else if byte == b'"' {
            quote = true;
        } else if byte == b'.'
            && !(index > 0
                && index + 1 < bytes.len()
                && bytes[index - 1].is_ascii_digit()
                && bytes[index + 1].is_ascii_digit())
        {
            let clause = source[start..index].trim();
            if !clause.is_empty() {
                clauses.push(clause.to_owned());
            }
            start = index + 1;
        }
    }
    clauses
}

fn without_line_comments(source: &str) -> String {
    let mut output = String::with_capacity(source.len());
    let mut characters = source.chars().peekable();
    let mut quote = false;
    let mut escaped = false;
    while let Some(character) = characters.next() {
        if quote {
            output.push(character);
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                quote = false;
            }
        } else if character == '"' {
            quote = true;
            output.push(character);
        } else if character == '/' && characters.peek() == Some(&'/') {
            let _ = characters.next();
            for comment in characters.by_ref() {
                if comment == '\n' {
                    output.push('\n');
                    break;
                }
            }
        } else {
            output.push(character);
        }
    }
    output
}

fn parse_rule_atom(source: &str) -> Option<RuleAtom> {
    let source = source.trim();
    let open = find_outside(source, "(")?;
    if !source.ends_with(')') {
        return None;
    }
    let name = source[..open].trim();
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return None;
    }
    Some(RuleAtom {
        name: name.to_owned(),
        arguments: split_top_level(&source[open + 1..source.len() - 1], ',')
            .into_iter()
            .map(parse_rule_term)
            .collect(),
    })
}

fn parse_rule_term(source: &str) -> RuleTerm {
    let source = source.trim();
    if source.starts_with('"') && source.ends_with('"') {
        RuleTerm::Literal(EngineType::Symbol)
    } else if source.parse::<i64>().is_ok() {
        RuleTerm::Literal(EngineType::Number)
    } else if source.parse::<f64>().is_ok() {
        RuleTerm::Literal(EngineType::Float)
    } else {
        RuleTerm::Variable(source.to_owned())
    }
}

fn comparison_terms(source: &str) -> Option<(&str, &str)> {
    for operator in ["!=", "<=", ">=", "=", "<", ">"] {
        if let Some(index) = find_outside(source, operator) {
            return Some((&source[..index], &source[index + operator.len()..]));
        }
    }
    None
}

fn find_outside(source: &str, needle: &str) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut quote = false;
    let mut escaped = false;
    let mut depth = 0usize;
    let mut index = 0;
    while index + needle.len() <= bytes.len() {
        let byte = bytes[index];
        if quote {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                quote = false;
            }
        } else if byte == b'"' {
            quote = true;
        } else if byte == b'(' {
            if needle == "(" && depth == 0 {
                return Some(index);
            }
            depth += 1;
        } else if byte == b')' {
            depth = depth.saturating_sub(1);
        } else if depth == 0 && source[index..].starts_with(needle) {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn split_top_level(source: &str, separator: char) -> Vec<&str> {
    let bytes = source.as_bytes();
    let separator = separator as u8;
    let mut parts = Vec::new();
    let mut start = 0;
    let mut quote = false;
    let mut escaped = false;
    let mut depth = 0usize;
    for (index, byte) in bytes.iter().copied().enumerate() {
        if quote {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                quote = false;
            }
        } else if byte == b'"' {
            quote = true;
        } else if byte == b'(' {
            depth += 1;
        } else if byte == b')' {
            depth = depth.saturating_sub(1);
        } else if byte == separator && depth == 0 {
            parts.push(&source[start..index]);
            start = index + 1;
        }
    }
    parts.push(&source[start..]);
    parts
}

fn builtin_declarations() -> Vec<String> {
    BUILTINS
        .iter()
        .map(|builtin| declaration(builtin.name, builtin.types))
        .collect()
}
fn declaration(name: &str, types: &[EngineType]) -> String {
    format!(
        ".decl {name}({})",
        types
            .iter()
            .enumerate()
            .map(|(index, kind)| format!("v{index}:{}", souffle_type_name(*kind)))
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn souffle_type(value_type: QueryValueType) -> EngineType {
    match value_type {
        QueryValueType::Integer | QueryValueType::Boolean => EngineType::Number,
        QueryValueType::Float => EngineType::Float,
        QueryValueType::String
        | QueryValueType::Datetime
        | QueryValueType::Entity
        | QueryValueType::Section => EngineType::Symbol,
    }
}
fn souffle_type_name(value_type: EngineType) -> &'static str {
    match value_type {
        EngineType::Symbol => "symbol",
        EngineType::Number => "number",
        EngineType::Float => "float",
    }
}
fn sqlite_type(value_type: EngineType) -> &'static str {
    match value_type {
        EngineType::Symbol => "TEXT",
        EngineType::Number => "INTEGER",
        EngineType::Float => "REAL",
    }
}
fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}
fn builtin_arity(name: &str) -> Option<usize> {
    BUILTINS
        .iter()
        .find_map(|builtin| (builtin.name == name).then_some(builtin.types.len()))
}
fn builtin_types(name: &str) -> Option<&'static [EngineType]> {
    BUILTINS
        .iter()
        .find_map(|builtin| (builtin.name == name).then_some(builtin.types))
}
fn section_exists(graph: &GraphIndex, reference: &str) -> bool {
    graph.sections.iter().enumerate().any(|(index, section)| {
        section
            .id
            .as_ref()
            .is_some_and(|id| id.as_str() == reference)
            || node_identity(graph, &GraphNode::Section(index)).as_deref() == Some(reference)
    })
}
fn datetime_is_valid(value: &str) -> bool {
    format!("value = {value}")
        .parse::<toml_edit::DocumentMut>()
        .ok()
        .and_then(|document| document["value"].as_datetime().cloned())
        .is_some()
}
fn add_relation_facts(
    facts: &mut HashMap<&str, Vec<Vec<SqlValue>>>,
    source: &str,
    predicate: &str,
    target: &str,
    properties: &BTreeMap<String, Value>,
    schema: Option<&BTreeMap<String, PropertyConfig>>,
) {
    facts.get_mut("relation").unwrap().push(vec![
        SqlValue::Text(source.to_owned()),
        SqlValue::Text(predicate.to_owned()),
        SqlValue::Text(target.to_owned()),
    ]);
    let Some(schema) = schema else {
        return;
    };
    for (key, value) in properties {
        let Some(property) = schema.get(key) else {
            continue;
        };
        add_property_values(facts, PropertyOwner::Relation, property, value, |value| {
            vec![
                SqlValue::Text(source.to_owned()),
                SqlValue::Text(predicate.to_owned()),
                SqlValue::Text(target.to_owned()),
                SqlValue::Text(key.clone()),
                value,
            ]
        });
    }
}

fn add_entity_property_facts(
    facts: &mut HashMap<&str, Vec<Vec<SqlValue>>>,
    entity: &str,
    properties: &BTreeMap<String, Value>,
    schema: &BTreeMap<String, PropertyConfig>,
) {
    for (key, value) in properties {
        let Some(property) = schema.get(key) else {
            continue;
        };
        add_property_values(facts, PropertyOwner::Entity, property, value, |value| {
            vec![
                SqlValue::Text(entity.to_owned()),
                SqlValue::Text(key.clone()),
                value,
            ]
        });
    }
}

fn add_property_values(
    facts: &mut HashMap<&str, Vec<Vec<SqlValue>>>,
    owner: PropertyOwner,
    property: &PropertyConfig,
    value: &Value,
    row: impl Fn(SqlValue) -> Vec<SqlValue>,
) {
    let scalar_type = match property.property_type {
        PropertyType::String => Some(ScalarType::String),
        PropertyType::Integer => Some(ScalarType::Integer),
        PropertyType::Float => Some(ScalarType::Float),
        PropertyType::Boolean => Some(ScalarType::Boolean),
        PropertyType::Datetime => Some(ScalarType::Datetime),
        PropertyType::Array => property.items,
    };
    let Some(scalar_type) = scalar_type else {
        return;
    };
    let name = property_builtin_name(owner, scalar_type);
    let values: Vec<&Value> = if property.property_type == PropertyType::Array {
        value
            .as_array()
            .map(|array| array.iter().collect())
            .unwrap_or_default()
    } else {
        vec![value]
    };
    for value in values {
        if let Some(value) = sql_property_value(value, scalar_type) {
            facts.get_mut(name).unwrap().push(row(value));
        }
    }
}

#[derive(Clone, Copy)]
enum PropertyOwner {
    Entity,
    Relation,
}

fn property_builtin_name(owner: PropertyOwner, scalar_type: ScalarType) -> &'static str {
    match (owner, scalar_type) {
        (PropertyOwner::Entity, ScalarType::String) => "entity_property_string",
        (PropertyOwner::Entity, ScalarType::Integer) => "entity_property_integer",
        (PropertyOwner::Entity, ScalarType::Float) => "entity_property_float",
        (PropertyOwner::Entity, ScalarType::Boolean) => "entity_property_boolean",
        (PropertyOwner::Entity, ScalarType::Datetime) => "entity_property_datetime",
        (PropertyOwner::Relation, ScalarType::String) => "relation_property_string",
        (PropertyOwner::Relation, ScalarType::Integer) => "relation_property_integer",
        (PropertyOwner::Relation, ScalarType::Float) => "relation_property_float",
        (PropertyOwner::Relation, ScalarType::Boolean) => "relation_property_boolean",
        (PropertyOwner::Relation, ScalarType::Datetime) => "relation_property_datetime",
    }
}

fn sql_property_value(value: &Value, scalar_type: ScalarType) -> Option<SqlValue> {
    match scalar_type {
        ScalarType::String => value.as_str().map(|value| SqlValue::Text(value.to_owned())),
        ScalarType::Integer => value.as_integer().map(SqlValue::Integer),
        ScalarType::Float => value.as_float().map(SqlValue::Real),
        ScalarType::Boolean => value
            .as_bool()
            .map(|value| SqlValue::Integer(i64::from(value))),
        ScalarType::Datetime => value
            .as_datetime()
            .map(|value| SqlValue::Text(value.to_string())),
    }
}
fn node_identity(graph: &GraphIndex, node: &GraphNode) -> Option<String> {
    match node {
        GraphNode::Document(index) => Some(
            graph
                .documents
                .get(*index)?
                .path
                .to_string_lossy()
                .into_owned(),
        ),
        GraphNode::Entity(id) | GraphNode::ExternalUri(id) => Some(id.clone()),
        GraphNode::Section(index) => {
            let section = graph.sections.get(*index)?;
            let id = section.id.as_ref()?;
            let document = &graph.documents[section.document];
            Some(document.entity.as_ref().map_or_else(
                || format!("{}#{}", document.path.display(), id.as_str()),
                |entity| format!("{entity}#{}", id.as_str()),
            ))
        }
        GraphNode::Unresolved(_) => None,
    }
}

fn mask_strings_and_comments(source: &str) -> Result<String, LogicError> {
    let mut output = String::with_capacity(source.len());
    let mut quote = false;
    let mut escaped = false;
    let mut line_comment = false;
    let mut block_comment = false;
    let mut characters = source.chars().peekable();
    while let Some(character) = characters.next() {
        if line_comment {
            if character == '\n' {
                line_comment = false;
                output.push(character);
            } else {
                output.push(' ');
            }
            continue;
        }
        if block_comment {
            if character == '*' && characters.peek() == Some(&'/') {
                block_comment = false;
                output.push_str("  ");
                let _ = characters.next();
            } else {
                output.push(if character == '\n' { '\n' } else { ' ' });
            }
            continue;
        }
        if quote {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                quote = false;
            }
            output.push(if character == '\n' { '\n' } else { ' ' });
            continue;
        }
        if character == '/' && characters.peek() == Some(&'/') {
            line_comment = true;
            output.push_str("  ");
            let _ = characters.next();
        } else if character == '/' && characters.peek() == Some(&'*') {
            block_comment = true;
            output.push_str("  ");
            let _ = characters.next();
        } else if character == '"' {
            quote = true;
            output.push(' ');
        } else {
            output.push(character);
        }
    }
    if quote {
        return Err(LogicError::InvalidRule(
            "unterminated string literal".to_owned(),
        ));
    }
    if block_comment {
        return Err(LogicError::InvalidRule(
            "unterminated block comment; close it with `*/`".to_owned(),
        ));
    }
    Ok(output)
}
fn reject_unsupported(source: &str) -> Result<(), LogicError> {
    let forbidden = [
        "#",
        ".decl",
        ".input",
        ".output",
        ".include",
        ".component",
        ".init",
        ".type",
        ".pragma",
        "functor",
        "@",
        "[",
        "]",
        ";",
        "{",
    ];
    if source.contains('%') {
        // `%` is a comment marker in some Datalog dialects but not here, and an
        // unmasked comment body parses as stray clause text further on.
        return Err(LogicError::InvalidRule(
            "`%` is not supported; comments use `//` or `/* */`".to_owned(),
        ));
    }
    if let Some(token) = forbidden.into_iter().find(|token| source.contains(token)) {
        return Err(LogicError::UnsupportedConstruct(token.to_owned()));
    }
    if source
        .lines()
        .any(|line| line.trim_start().starts_with('.'))
    {
        return Err(LogicError::UnsupportedConstruct("directive".to_owned()));
    }
    Ok(())
}
fn quote_clause(clause: &str) -> String {
    const LIMIT: usize = 60;
    let collapsed = clause.split_whitespace().collect::<Vec<_>>().join(" ");
    let truncated = collapsed
        .char_indices()
        .nth(LIMIT)
        .map_or(collapsed.clone(), |(index, _)| {
            format!("{}...", &collapsed[..index])
        });
    format!("{truncated:?}")
}

fn clauses(source: &str) -> Result<Vec<&str>, LogicError> {
    if !source.trim().is_empty() && !source.trim_end().ends_with('.') {
        Err(LogicError::InvalidRule(
            "each rule must end with a period".to_owned(),
        ))
    } else {
        let bytes = source.as_bytes();
        let mut clauses = Vec::new();
        let mut start = 0;
        for (index, byte) in bytes.iter().copied().enumerate() {
            if byte == b'.'
                && !(index > 0
                    && index + 1 < bytes.len()
                    && bytes[index - 1].is_ascii_digit()
                    && bytes[index + 1].is_ascii_digit())
            {
                let clause = source[start..index].trim();
                if !clause.is_empty() {
                    clauses.push(clause);
                }
                start = index + 1;
            }
        }
        Ok(clauses)
    }
}
fn predicate_calls(source: &str) -> Result<Vec<(String, usize)>, LogicError> {
    let bytes = source.as_bytes();
    let mut calls = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_alphabetic() || bytes[index] == b'_' {
            let start = index;
            index += 1;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
            {
                index += 1;
            }
            let name = &source[start..index];
            let mut parenthesis = index;
            while parenthesis < bytes.len() && bytes[parenthesis].is_ascii_whitespace() {
                parenthesis += 1;
            }
            if parenthesis < bytes.len() && bytes[parenthesis] == b'(' {
                let end = matching_parenthesis(source, parenthesis)?;
                calls.push((name.to_owned(), arity(&source[parenthesis + 1..end])));
                index = end + 1;
            }
        } else {
            index += 1;
        }
    }
    Ok(calls)
}
fn predicate_call(source: &str) -> Result<Option<(String, usize)>, LogicError> {
    let mut calls = predicate_calls(source)?;
    Ok((calls.len() == 1).then(|| calls.pop().expect("one call")))
}
fn matching_parenthesis(source: &str, start: usize) -> Result<usize, LogicError> {
    let mut depth = 0;
    for (offset, byte) in source.as_bytes()[start..].iter().enumerate() {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(start + offset);
                }
            }
            _ => {}
        }
    }
    Err(LogicError::InvalidRule(
        "unclosed predicate call".to_owned(),
    ))
}
fn arity(arguments: &str) -> usize {
    if arguments.trim().is_empty() {
        0
    } else {
        arguments.split(',').count()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LogicError {
    InvalidRule(String),
    UnsupportedConstruct(String),
    ReservedPredicate(String),
    UnknownPredicate(String),
    ArityMismatch {
        predicate: String,
        expected: usize,
        found: usize,
    },
    QueryPredicateMissing {
        query: String,
        predicate: String,
    },
    QueryArityMismatch {
        query: String,
        predicate: String,
        expected: usize,
        found: usize,
    },
    PredicateTypeConflict {
        predicate: String,
        position: usize,
    },
}
impl fmt::Display for LogicError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule(reason) => write!(formatter, "invalid repository logic: {reason}"),
            Self::UnsupportedConstruct(token) => write!(
                formatter,
                "repository logic uses unsupported construct {token:?}"
            ),
            Self::ReservedPredicate(name) => write!(
                formatter,
                "repository logic cannot define reserved predicate {name:?}"
            ),
            Self::UnknownPredicate(name) => write!(
                formatter,
                "unknown predicate {name:?}; if the call should remain, define or correct the predicate and inspect available built-ins with `docgraph describe --all`"
            ),
            Self::ArityMismatch {
                predicate,
                expected,
                found,
            } => write!(
                formatter,
                "predicate {predicate:?} has arity {found}, expected {expected}; if the call should remain, align its ordered arguments with the predicate declaration (inspect built-ins with `docgraph describe --all`)"
            ),
            Self::QueryPredicateMissing { query, predicate } => write!(
                formatter,
                "query {query:?} references unknown predicate {predicate:?}; if the query should remain, define the predicate or correct `[query.{query}].predicate`, then inspect it with `docgraph describe query {query}`"
            ),
            Self::QueryArityMismatch {
                query,
                predicate,
                expected,
                found,
            } => write!(
                formatter,
                "query {query:?} declares {found} arguments but predicate {predicate:?} has arity {expected}; align the ordered `[query.{query}].arguments` with the predicate positions (inspect the query with `docgraph describe query {query}`)"
            ),
            Self::PredicateTypeConflict {
                predicate,
                position,
            } => write!(
                formatter,
                "predicate {predicate:?} has conflicting types at position {}",
                position + 1
            ),
        }
    }
}
impl Error for LogicError {}
#[derive(Debug)]
pub enum QueryError {
    Logic(LogicError),
    UnknownQuery(String),
    InputBinding {
        expected: Vec<String>,
        found: Vec<String>,
    },
    InputType {
        argument: String,
        expected: QueryValueType,
    },
    RuntimeUnavailable,
    RuntimeOverrideMissing(PathBuf),
    Timeout,
    Execution(String),
    Io {
        path: PathBuf,
        error: std::io::Error,
    },
    OutputArity {
        expected: usize,
        found: usize,
    },
    OutputType {
        argument: String,
        expected: QueryValueType,
    },
}
impl From<LogicError> for QueryError {
    fn from(error: LogicError) -> Self {
        Self::Logic(error)
    }
}
impl fmt::Display for QueryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Logic(error) => error.fmt(formatter),
            Self::UnknownQuery(name) => write!(formatter, "unknown named query {name:?}"),
            Self::InputBinding { expected, found } => write!(
                formatter,
                "query inputs must be {expected:?}, found {found:?}"
            ),
            Self::InputType { argument, expected } => {
                write!(formatter, "query input {argument:?} must be {expected:?}")
            }
            Self::RuntimeUnavailable => write!(
                formatter,
                "docgraph logic runtime is unavailable; install the companion executable or set {RUNTIME_OVERRIDE}"
            ),
            Self::RuntimeOverrideMissing(path) => write!(
                formatter,
                "{RUNTIME_OVERRIDE} names {}, which was not found; install the logic runtime there or unset {RUNTIME_OVERRIDE} to use the packaged runtime",
                path.display()
            ),
            Self::Timeout => write!(
                formatter,
                "repository query exceeded the five-second limit and was killed"
            ),
            Self::Execution(error) => write!(formatter, "repository query failed: {error}"),
            Self::Io { path, error } => {
                write!(formatter, "cannot access {}: {error}", path.display())
            }
            Self::OutputArity { expected, found } => write!(
                formatter,
                "query returned {found} columns, expected {expected}"
            ),
            Self::OutputType { argument, expected } => {
                write!(formatter, "query output {argument:?} is not {expected:?}")
            }
        }
    }
}
impl Error for QueryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Logic(error) => Some(error),
            Self::Io { error, .. } => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output_query(predicate: &str, value_type: QueryValueType) -> NamedQueryConfig {
        NamedQueryConfig {
            description: "test".to_owned(),
            predicate: predicate.to_owned(),
            arguments: vec![QueryArgumentConfig {
                name: "value".to_owned(),
                mode: ArgumentMode::Output,
                value_type,
                default: None,
            }],
        }
    }

    #[test]
    fn accepts_recursion_negation_and_comparisons_but_not_engine_escape_hatches() {
        let module = LogicModule::parse("reachable(x, y) :- relation(x, \"links\", y).\nreachable(x, z) :- relation(x, \"links\", y), reachable(y, z).\nblocked(x) :- entity_state(x, \"blocked\").\nactionable(x) :- entity(x), !blocked(x), x != \"archived\".\n").unwrap();
        assert_eq!(module.predicate_arity("reachable"), Some(2));
        for source in [
            ".output entity",
            "#include \"other.dl\"",
            ".component X {}",
            "p(x) :- @fun(x).",
        ] {
            assert!(
                matches!(
                    LogicModule::parse(source),
                    Err(LogicError::UnsupportedConstruct(_))
                ),
                "{source}"
            );
        }
    }

    #[test]
    fn accepts_provider_neutral_external_entity_facts() {
        let module = LogicModule::parse(
            "actionable(x) :- external_entity(x), external_entity_provider(x, \"github\"), external_entity_kind(x, \"issue\"), external_entity_state(x, \"open\"), external_entity_title(x, title), external_entity_url(x, url), external_entity_freshness(x, freshness), external_entity_attribute(x, \"repository\", \"owner/repo\").\n",
        )
        .unwrap();
        assert_eq!(module.predicate_arity("actionable"), Some(1));
    }

    #[test]
    fn every_builtin_has_complete_discovery_metadata() {
        let predicates = builtin_predicates().collect::<Vec<_>>();
        assert_eq!(predicates.len(), BUILTINS.len());
        for (predicate, builtin) in predicates.iter().zip(BUILTINS) {
            assert_eq!(predicate.name, builtin.name);
            assert_eq!(predicate.arguments.len(), builtin.types.len());
            assert_eq!(predicate.value_shapes.len(), builtin.types.len());
        }
    }

    #[test]
    fn predicate_diagnostics_offer_conditional_discovery_guidance() {
        let arity = LogicError::QueryArityMismatch {
            query: "task_blockers".to_owned(),
            predicate: "task_blockers".to_owned(),
            expected: 2,
            found: 1,
        }
        .to_string();
        assert!(arity.contains("declares 1 arguments"));
        assert!(arity.contains("align the ordered"));
        assert!(arity.contains("docgraph describe query task_blockers"));

        let unknown = LogicError::UnknownPredicate("mystery".to_owned()).to_string();
        assert!(unknown.contains("if the call should remain"));
        assert!(unknown.contains("docgraph describe --all"));
    }

    #[test]
    fn comments_are_masked_before_clauses_are_split() {
        for comment in [
            "// a comment with a period.",
            "/* a block comment with a period. */",
            "/* a block\n   comment spanning lines. */",
        ] {
            let source = format!("{comment}\nall_risk(x) :- entity_type(x, \"risk\").\n");
            let module =
                LogicModule::parse(&source).unwrap_or_else(|error| panic!("{comment}: {error}"));
            assert_eq!(module.predicates["all_risk"], 1);
        }
    }

    #[test]
    fn rejects_percent_comments_with_an_actionable_message() {
        let error = LogicModule::parse("% a comment with a period.\np(x) :- entity(x).\n")
            .expect_err("`%` is not part of the supported subset");
        assert!(error.to_string().contains("//"), "{error}");
    }

    #[test]
    fn rejects_unterminated_block_comments() {
        let error = LogicModule::parse("/* never closed\np(x) :- entity(x).\n")
            .expect_err("an unclosed block comment swallows the rule");
        assert!(error.to_string().contains("block comment"), "{error}");
    }

    #[test]
    fn percent_inside_a_string_literal_is_not_a_comment() {
        let module = LogicModule::parse("p(x) :- entity_type(x, \"100% risk\").\n").unwrap();
        assert_eq!(module.predicates["p"], 1);
    }

    #[test]
    fn bodyless_clause_error_names_the_offending_clause() {
        let error = LogicModule::parse("stray_fact.\np(x) :- entity(x).\n")
            .expect_err("facts have no body");
        assert!(error.to_string().contains("stray_fact"), "{error}");
    }

    #[test]
    fn requires_period_terminated_souffle_rules() {
        assert!(matches!(
            LogicModule::parse("p(x) :- entity(x)"),
            Err(LogicError::InvalidRule(_))
        ));
    }

    #[test]
    fn infers_intermediate_numeric_types_from_literals_and_query_abis() {
        let logic = LogicModule::parse(
            "intermediate(value) :- value = 1.5.\nanswer(value) :- intermediate(value).\n",
        )
        .unwrap();
        let queries = BTreeMap::from([(
            "answer".to_owned(),
            output_query("answer", QueryValueType::Float),
        )]);
        let inferred = infer_predicate_types(&logic, &queries).unwrap();
        assert_eq!(inferred["intermediate"], vec![EngineType::Float]);
        assert_eq!(inferred["answer"], vec![EngineType::Float]);
    }

    #[test]
    fn rejects_conflicting_query_and_rule_types() {
        let logic = LogicModule::parse("answer(value) :- value = 1.5.\n").unwrap();
        let queries = BTreeMap::from([(
            "answer".to_owned(),
            output_query("answer", QueryValueType::Integer),
        )]);
        assert!(matches!(
            infer_predicate_types(&logic, &queries),
            Err(LogicError::PredicateTypeConflict { .. })
        ));
    }
    #[test]
    fn unavailable_runtime_has_an_explicit_cross_platform_error() {
        assert!(
            QueryError::RuntimeUnavailable
                .to_string()
                .contains(RUNTIME_OVERRIDE)
        );
    }
    #[test]
    fn missing_override_runtime_names_the_override_and_path() {
        let path = Path::new("target/logic-runtime/missing/docgraph-logic-runtime");
        let not_found = std::io::Error::from(std::io::ErrorKind::NotFound);
        let error = spawn_error(path, true, &not_found);
        assert!(matches!(error, QueryError::RuntimeOverrideMissing(_)));
        let message = error.to_string();
        assert!(message.contains(RUNTIME_OVERRIDE));
        assert!(message.contains(&path.display().to_string()));
        assert!(matches!(
            spawn_error(path, false, &not_found),
            QueryError::Execution(_)
        ));
        assert!(matches!(
            spawn_error(
                path,
                true,
                &std::io::Error::from(std::io::ErrorKind::PermissionDenied)
            ),
            QueryError::Execution(_)
        ));
    }
    #[test]
    fn sqlite_input_uses_a_windows_file_uri() {
        let path = Path::new(r"C:\tmp\docgraph\facts.sqlite");
        let location = sqlite_database_uri(path);
        if cfg!(windows) {
            assert_eq!(location, "file:///C:/tmp/docgraph/facts.sqlite");
        } else {
            assert_eq!(location, path.to_string_lossy());
        }
    }

    #[test]
    fn packaged_runtime_is_found_beside_the_executable_then_one_directory_up() {
        let root =
            std::env::temp_dir().join(format!("docgraph-runtime-lookup-{}", std::process::id()));
        let bins = root.join(".mise-bins");
        fs::create_dir_all(&bins).unwrap();
        let executable = bins.join("docgraph.exe");
        let runtime_name = packaged_runtime_names()[0];

        assert_eq!(packaged_runtime(&executable), None);

        let installed = root.join(runtime_name);
        fs::write(&installed, b"").unwrap();
        assert_eq!(packaged_runtime(&executable), Some(installed));

        let beside = bins.join(runtime_name);
        fs::write(&beside, b"").unwrap();
        assert_eq!(packaged_runtime(&executable), Some(beside));

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn packaged_runtime_name_is_engine_opaque() {
        assert_eq!(packaged_runtime_names()[0], "docgraph-logic-runtime");
        assert!(
            packaged_runtime_names()
                .iter()
                .all(|name| !name.to_ascii_lowercase().contains("souffle"))
        );
    }
}
