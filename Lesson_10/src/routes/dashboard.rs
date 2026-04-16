use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::DashboardStats;

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    stats: DashboardStats,
}

pub async fn index(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();

    let total_agents: i64 = conn
        .query_row("SELECT COUNT(*) FROM agents", [], |r| r.get(0))
        .unwrap();
    let total_visits: i64 = conn
        .query_row("SELECT COUNT(*) FROM visits", [], |r| r.get(0))
        .unwrap();
    let active_visits: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM visits WHERE status != 'follow_up' OR follow_up_state = 'ongoing'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let resolved_visits: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM visits WHERE follow_up_state = 'resolved'",
            [],
            |r| r.get(0),
        )
        .unwrap();

    let mut stmt = conn
        .prepare(
            "SELECT ai.name, COUNT(*) as cnt
             FROM visits v JOIN ailments ai ON v.ailment_id = ai.id
             GROUP BY ai.name ORDER BY cnt DESC LIMIT 5"
        )
        .unwrap();
    let top_ailments: Vec<(String, i64)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = DashboardTemplate {
        stats: DashboardStats {
            total_agents,
            total_visits,
            active_visits,
            resolved_visits,
            top_ailments,
        },
    };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
