use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Agent {
    pub id: i64,
    pub name: String,
    pub model: String,
    pub framework: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct Ailment {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub severity: String,
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct AgentWithAilments {
    pub agent: Agent,
    pub ailments: Vec<Ailment>,
}

#[derive(Debug, Serialize)]
pub struct Treatment {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub target_ailments: String,
}

#[derive(Debug, Serialize)]
pub struct Visit {
    pub id: i64,
    pub agent_name: String,
    pub ailment_name: String,
    pub treatment_name: Option<String>,
    pub status: String,
    pub follow_up_state: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct DashboardStats {
    pub total_agents: i64,
    pub total_visits: i64,
    pub active_visits: i64,
    pub resolved_visits: i64,
    pub top_ailments: Vec<(String, i64)>,
}
