//! Core domain model and repository services for docgraph.

mod changes;
mod config;
mod corpus;
mod derived_index;
mod embedding;
mod external;
mod generated_frontmatter;
mod graph;
mod identity;
mod instructions;
mod mutation;
mod repository;
mod retrieval;
mod skill;
mod state;
mod validation;

pub use config::{
    AgentInstructionsConfig, ArgumentMode, CommandConfig, CommandOperation, ConfigDiagnostic,
    ConfigLoadError, DiagnosticSeverity, DocumentsConfig, EmbeddingConfig, EmbeddingFallback,
    EntityTypeConfig, ExternalEntitiesConfig, ExternalSourceConfig, FrontmatterConfig,
    GitReferenceConfig, NamedQueryConfig, ProjectConfig, PropertyConfig, PropertyType,
    QueryArgumentConfig, QueryValueType, RelationTypeConfig, RepositoryConfig, ScalarType,
    ScalarValue, SkillFrontmatterValue, SkillTarget, SourceSpan, StateConfig, ValidationConfig,
    WorkflowConfig, validate_skill_frontmatter, validate_skill_targets,
};
pub use corpus::{CanonicalCorpus, CorpusError, CorpusFile, RepositoryFingerprint};
pub use derived_index::DerivedSearchHit;
pub use embedding::{
    CommandEmbeddingProvider, EmbeddingError, EmbeddingProvider, SemanticSearchHit,
    SemanticSearchMode, SemanticSearchResult,
};
pub use external::{
    DerivedExternalEntity, ExternalCacheError, ExternalEntityCache, ExternalEntityRecord,
    ExternalEntityService, ExternalEntitySource, ExternalEntityView, ExternalFallback,
    ExternalFreshness, ExternalIdentity, ExternalReadResult, ExternalSearchResult,
    ExternalSourceCapabilities, ExternalSourceError, ExternalSourceErrorKind,
    GithubExternalEntitySource,
};
pub use generated_frontmatter::{
    GeneratedBlockError, GeneratedBlockStatus, GeneratedFrontmatterIndex,
    check_generated_frontmatter, sync_generated_frontmatter,
};
pub use graph::{
    DiagnosticKind as GraphDiagnosticKind, DocumentNode, EntityNode, GraphDiagnostic, GraphIndex,
    GraphLocation, GraphNode, Relation, RelationOrigin, SectionNode,
};
pub use instructions::{
    InstructionChange, InstructionError, InstructionService, InstructionStatus,
};
pub use mutation::{
    Adoption, FileChange, MutationError, MutationPlan, MutationRequest, MutationService,
};
pub use repository::{DiscoveryError, Repository};
pub use retrieval::{GraphTraversal, Neighbor, TraversalDirection, TraversalStep};
pub use skill::{
    PORTABLE_SKILL_CONTRACT_VERSION, PortableSkillChange, PortableSkillError, PortableSkillService,
    PortableSkillStatus,
};
pub use state::{DerivedState, DerivedStateError, DerivedStatePaths, IndexStatus};
pub use validation::{ValidationDiagnostic, ValidationLocation, ValidationReport, Validator};

/// Repository schema implemented by this pre-release workspace.
pub const SCHEMA_VERSION: u32 = 1;
pub use changes::{
    ChangeDiagnostic, ManagedChange, ManagedChangeReport, ManagedChangeValidator, SemanticChange,
    SemanticChangeReport, SemanticChangeReviewer, SemanticRelation, SemanticSection,
};
