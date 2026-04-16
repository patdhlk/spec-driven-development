use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::{Agent, AgentWithAilments, Ailment};

#[derive(Template)]
#[template(path = "agents_list.html")]
struct AgentsListTemplate {
    agents: Vec<Agent>,
}

#[derive(Template)]
#[template(path = "agent_detail.html")]
struct AgentDetailTemplate {
    agent_with_ailments: AgentWithAilments,
}

pub async fn list(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, name, model, framework, created_at FROM agents ORDER BY name")
        .unwrap();
    let agents: Vec<Agent> = stmt
        .query_map([], |row| {
            Ok(Agent {
                id: row.get(0)?,
                name: row.get(1)?,
                model: row.get(2)?,
                framework: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = AgentsListTemplate { agents };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}

pub async fn detail(db: web::Data<Mutex<Connection>>, path: web::Path<i64>) -> HttpResponse {
    let agent_id = path.into_inner();
    let conn = db.lock().unwrap();

    let agent = conn
        .query_row(
            "SELECT id, name, model, framework, created_at FROM agents WHERE id = ?1",
            [agent_id],
            |row| {
                Ok(Agent {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    model: row.get(2)?,
                    framework: row.get(3)?,
                    created_at: row.get(4)?,
                })
            },
        );

    let agent = match agent {
        Ok(a) => a,
        Err(_) => return HttpResponse::NotFound().body("Agent not found"),
    };

    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.code, a.name, a.severity, a.description
             FROM ailments a
             JOIN agent_ailments aa ON a.id = aa.ailment_id
             WHERE aa.agent_id = ?1
             ORDER BY a.code"
        )
        .unwrap();
    let ailments: Vec<Ailment> = stmt
        .query_map([agent_id], |row| {
            Ok(Ailment {
                id: row.get(0)?,
                code: row.get(1)?,
                name: row.get(2)?,
                severity: row.get(3)?,
                description: row.get(4)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = AgentDetailTemplate {
        agent_with_ailments: AgentWithAilments { agent, ailments },
    };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
