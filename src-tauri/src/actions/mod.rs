// Action executor - routes actions to appropriate domain services
// This module handles parsing and routing only, domain logic is in services/

use regex::Regex;
use sea_orm::DatabaseConnection;
use std::collections::HashMap;

use crate::services::diet;

#[derive(Debug, Clone, PartialEq)]
pub enum ActionOperation {
    Create,
    Read,
    Update,
    Delete,
}

#[derive(Debug, Clone)]
pub struct Action {
    pub operation: ActionOperation,
    pub action_type: String,
    pub data: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct ActionTagMatch {
    pub start: usize,
    pub end: usize,
    pub raw: String,
    pub action_type: String,
    pub data: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct ActionResult {
    pub success: bool,
    pub action: Action,
    pub result: Option<String>,
    pub error: Option<String>,
}

pub struct ActionExecutionSummary {
    pub feedback: Option<String>,
    pub has_actions: bool,
    pub read_results: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ActionContext {
    pub channel_id: Option<String>,
    pub platform: Option<String>,
}

// ============================================================
// Action parsing
// ============================================================

pub fn parse_actions(response: &str) -> Vec<Action> {
    let mut actions = Vec::new();

    for tag in parse_action_tags(response) {
        if let Some(operation) = resolve_operation(&tag.action_type) {
            actions.push(Action {
                operation,
                action_type: tag.action_type,
                data: tag.data,
            });
        }
    }

    actions
}

pub fn parse_action_tags(response: &str) -> Vec<ActionTagMatch> {
    let tag_pattern = Regex::new(r"<([^|\r\n>]+)(?:\|([^\r\n]*))?>").expect("valid regex");
    let mut matches = Vec::new();

    for captures in tag_pattern.captures_iter(response) {
        let Some(matched) = captures.get(0) else {
            continue;
        };
        let action_type = captures
            .get(1)
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();
        let fields_str = captures.get(2).map(|m| m.as_str().trim());
        let fields = parse_fields(fields_str);

        matches.push(ActionTagMatch {
            start: matched.start(),
            end: matched.end(),
            raw: matched.as_str().to_string(),
            action_type,
            data: fields,
        });
    }

    matches
}

fn parse_fields(fields_str: Option<&str>) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    if let Some(raw) = fields_str {
        for part in raw.split('|') {
            if let Some((key, value)) = part.split_once(':') {
                fields.insert(key.trim().to_string(), value.trim().to_string());
            }
        }
    }
    fields
}

fn resolve_operation(action_type: &str) -> Option<ActionOperation> {
    // Diet domain actions
    if diet::is_diet_action(action_type) {
        return match action_type {
            "meal" | "exercise" | "weight" | "daily_note" => {
                Some(ActionOperation::Create)
            }
            t if t.starts_with("update_") => Some(ActionOperation::Update),
            t if t.starts_with("delete_") => Some(ActionOperation::Delete),
            t if t.starts_with("read_") => Some(ActionOperation::Read),
            _ => None,
        };
    }

    // Future: Add other domain checks here
    // if spend::is_spend_action(action_type) { ... }

    None
}

pub fn is_known_action(action_type: &str) -> bool {
    resolve_operation(action_type).is_some()
}

// ============================================================
// Action execution - routes to domain services
// ============================================================

pub async fn execute_read_actions(
    actions: &[Action],
    db: &DatabaseConnection,
) -> Vec<ActionResult> {
    let mut results = Vec::new();
    for action in actions {
        let result = route_read_action(&action.action_type, &action.data, db).await;
        results.push(build_result(action.clone(), result));
    }
    results
}

pub async fn execute_cud_actions(actions: &[Action], db: &DatabaseConnection) -> Vec<ActionResult> {
    let mut results = Vec::new();
    for action in actions {
        let result = route_cud_action(&action.action_type, &action.data, db).await;
        results.push(build_result(action.clone(), result));
    }
    results
}

async fn route_read_action(
    action_type: &str,
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    // Route to diet service
    if diet::is_diet_action(action_type) {
        return diet::execute_read_action(action_type, data, db).await;
    }

    // Future: Route to other services
    // if spend::is_spend_action(action_type) {
    //     return spend::execute_read_action(action_type, data, db).await;
    // }

    Err(format!("Unknown read action: {}", action_type))
}

async fn route_cud_action(
    action_type: &str,
    data: &HashMap<String, String>,
    db: &DatabaseConnection,
) -> Result<String, String> {
    // Route to diet service
    if diet::is_diet_action(action_type) {
        return diet::execute_cud_action(action_type, data, db).await;
    }

    // Future: Route to other services
    // if spend::is_spend_action(action_type) {
    //     return spend::execute_cud_action(action_type, data, db).await;
    // }

    Err(format!("Unknown CUD action: {}", action_type))
}

// ============================================================
// Action execution orchestration
// ============================================================

pub async fn execute_actions_for_response(
    raw_response: &str,
    db: &DatabaseConnection,
) -> ActionExecutionSummary {
    execute_actions_for_response_with_context(raw_response, db, None).await
}

pub async fn execute_actions_for_response_with_context(
    raw_response: &str,
    db: &DatabaseConnection,
    context: Option<&ActionContext>,
) -> ActionExecutionSummary {
    let actions = parse_actions(raw_response);
    if actions.is_empty() {
        return ActionExecutionSummary {
            feedback: None,
            has_actions: false,
            read_results: Vec::new(),
        };
    }

    let _ = context;

    // Separate read and CUD actions
    let read_actions: Vec<_> = actions
        .iter()
        .cloned()
        .filter(|action| matches!(action.operation, ActionOperation::Read))
        .collect();
    let cud_actions: Vec<_> = actions
        .iter()
        .cloned()
        .filter(|action| !matches!(action.operation, ActionOperation::Read))
        .collect();

    // Execute actions
    let read_results = execute_read_actions(&read_actions, db).await;
    let cud_results = execute_cud_actions(&cud_actions, db).await;

    // Format results
    let feedback = format_action_feedback(&read_results, &cud_results);
    let read_results_list = format_read_results_list(&read_results);

    ActionExecutionSummary {
        feedback: if feedback.trim().is_empty() {
            None
        } else {
            Some(feedback)
        },
        has_actions: true,
        read_results: read_results_list,
    }
}

// ============================================================
// Result formatting
// ============================================================

pub fn format_read_results(results: &[ActionResult]) -> String {
    let parts = format_read_results_list(results);
    if parts.is_empty() {
        String::new()
    } else {
        parts.join("\n\n---\n\n")
    }
}

pub fn format_read_results_list(results: &[ActionResult]) -> Vec<String> {
    let mut parts = Vec::new();
    for result in results {
        if result.success {
            if let Some(text) = &result.result {
                parts.push(text.clone());
            }
        } else if let Some(error) = &result.error {
            parts.push(format!("READ_ERROR: {}", error));
        }
    }
    parts
}

pub fn format_action_feedback(
    read_results: &[ActionResult],
    cud_results: &[ActionResult],
) -> String {
    let mut sections = Vec::new();

    if !cud_results.is_empty() {
        let mut lines = vec!["WRITE_RESULTS:".to_string()];
        for result in cud_results {
            let status = if result.success { "OK" } else { "ERR" };
            let label = format_action_label_en(result);
            if result.success {
                lines.push(format!("{} {}", status, label));
            } else {
                let err = result
                    .error
                    .clone()
                    .unwrap_or_else(|| "unknown error".to_string());
                lines.push(format!("{} {} - {}", status, label, err));
            }
        }
        sections.push(lines.join("\n"));
    }

    let read_text = format_read_results(read_results);
    if !read_text.trim().is_empty() {
        sections.push(format!("READ_RESULTS:\n{}", read_text));
    }

    sections.join("\n\n")
}

fn format_action_label_en(result: &ActionResult) -> String {
    let action = &result.action;
    let operation = match action.operation {
        ActionOperation::Create => "create",
        ActionOperation::Update => "update",
        ActionOperation::Delete => "delete",
        ActionOperation::Read => "read",
    };

    // Get noun from domain service
    let noun = diet::get_action_noun(&action.action_type).unwrap_or(&action.action_type);

    let target = format_action_target(&action.data);
    if target.is_empty() {
        format!("{} {}", operation, noun)
    } else {
        format!("{} {} {}", operation, noun, target)
    }
}

fn format_action_target(data: &HashMap<String, String>) -> String {
    if let Some(id) = data.get("id") {
        return format!("[id={}]", id);
    }
    if let Some(date) = data.get("date") {
        return format!("[date={}]", date);
    }
    if let Some(name) = data.get("name") {
        return format!("[name={}]", name);
    }
    String::new()
}

fn build_result(action: Action, result: Result<String, String>) -> ActionResult {
    match result {
        Ok(value) => ActionResult {
            success: true,
            action,
            result: Some(value),
            error: None,
        },
        Err(err) => ActionResult {
            success: false,
            action,
            result: None,
            error: Some(err),
        },
    }
}
