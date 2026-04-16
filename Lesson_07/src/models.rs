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
