#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use axvora_harness::Harness;
use axvora_harness::context::{
    BudgetCategory, BudgetTracker, ContextProfile, DocIndex, KnowledgeGraph, RepoMapBudgets,
    SemanticIndex, assemble_task_context, estimate_tokens, generate_map, load_config,
    run_benchmarks, run_doctor,
};

fn workspace_root() -> PathBuf {
    let mut dir = std::env::current_dir().unwrap();
    if dir.ends_with("tools/harness") {
        dir.pop();
        dir.pop();
    }
    dir
}

#[test]
fn test_context_config_and_profiles() {
    let root = workspace_root();
    let cfg = load_config(&root).expect("failed to load config");
    assert_eq!(cfg.project, "AXVORA");
    assert!(cfg.context.profiles.contains_key("minimal"));
    assert!(cfg.context.profiles.contains_key("balanced"));
    assert!(cfg.context.profiles.contains_key("deep"));

    let balanced = cfg.context.profiles.get("balanced").unwrap();
    assert_eq!(balanced.retrieval_tokens, 8000);
    assert_eq!(balanced.map_lod, 2);
}

#[test]
fn test_budget_tracker_and_estimation() {
    let profile = ContextProfile {
        retrieval_tokens: 4000,
        source_tokens: 2000,
        docs_tokens: 1000,
        skill_tokens: 500,
        map_lod: 1,
    };
    let mut tracker = BudgetTracker::new("test", &profile);
    assert_eq!(tracker.total_budget, 4000);
    assert_eq!(tracker.remaining(), 4000);

    let test_code = "pub fn execute_transaction() -> Result<(), DatabaseError> { Ok(()) }";
    let tokens = estimate_tokens(test_code);
    assert!(tokens > 0 && tokens < 50);

    tracker.record(BudgetCategory::SourceCode, tokens);
    assert_eq!(tracker.total_used(), tokens);
    assert_eq!(tracker.remaining(), 4000 - tokens);
}

#[test]
fn test_semantic_index_and_repomap() {
    let root = workspace_root();
    let semantic = SemanticIndex::load(&root)
        .expect("io error")
        .expect("semantic index must exist");

    assert!(semantic.crate_count >= 20);
    assert!(semantic.symbol_count >= 1000);

    let matches = semantic.search("ModelError", 5);
    assert!(!matches.is_empty());
    assert!(matches.iter().any(|m| m.name.contains("ModelError")));

    let budgets = RepoMapBudgets {
        lod_0_tokens: 600,
        lod_1_tokens: 1800,
        lod_2_tokens: 4500,
        lod_3_tokens: 9000,
    };

    let map_lod0 =
        generate_map(&root, &semantic, None, 0, &budgets).expect("map generation failed");
    assert_eq!(map_lod0.lod, 0);
    assert!(map_lod0.content.contains("AXVORA Workspace Map"));

    let map_lod1 =
        generate_map(&root, &semantic, None, 1, &budgets).expect("map generation failed");
    assert_eq!(map_lod1.lod, 1);
    assert!(map_lod1.content.contains("Crates & Core Contracts"));
}

#[test]
fn test_doc_index_and_search() {
    let root = workspace_root();
    let doc_idx = DocIndex::load(&root)
        .expect("io error")
        .expect("doc index must exist");

    assert!(doc_idx.section_count >= 50);

    let matches = doc_idx.search("architecture rules", 5);
    assert!(!matches.is_empty());
    assert!(matches.iter().any(|m| m.file_path.contains("architecture")));
}

#[test]
fn test_knowledge_graph_and_impact() {
    let root = workspace_root();
    let cfg = load_config(&root).expect("config load failed");
    let graph = KnowledgeGraph::load(&root, &cfg.graph.graph_path).expect("graph load failed");

    assert!(graph.node_count() > 1000);
    assert!(graph.edge_count() > 1000);

    let impact = graph.impact_analysis("axvora-core", 2);
    assert!(!impact.matching_roots.is_empty());
    assert!(impact.affected_nodes_count > 0);
}

#[test]
fn test_context_doctor_health() {
    let root = workspace_root();
    let report = run_doctor(&root).expect("doctor run failed");
    assert!(report.healthy);
    assert!(
        report
            .items
            .iter()
            .any(|i| i.name == "knowledge_graph" && i.status == "PASS")
    );
    assert!(
        report
            .items
            .iter()
            .any(|i| i.name == "semantic_index" && i.status == "PASS")
    );
}

#[test]
fn test_benchmarks_and_targets() {
    let root = workspace_root();
    let report = run_benchmarks(&root).expect("benchmarks failed");
    assert!(report.average_token_reduction_pct >= 40.0);
    assert!(report.average_tool_reduction_pct >= 50.0);
    assert!(report.target_met);
}

#[test]
fn test_task_context_assembly() {
    let root = workspace_root();
    let h = Harness::open(&root).expect("failed to open harness");
    let pkg = assemble_task_context(&h, Some("T-CRYPTO-005"), Some("balanced"))
        .expect("task context assembly failed");

    assert_eq!(pkg.task_id, "T-CRYPTO-005");
    assert!(pkg.estimated_tokens <= pkg.max_budget);
    assert!(pkg.content.contains("Objective & Invariants"));
    assert!(pkg.content.contains("Acceptance Criteria"));
}
