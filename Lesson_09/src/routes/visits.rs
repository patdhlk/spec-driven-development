use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::Visit;

#[derive(Template)]
#[template(path = "visits_list.html")]
struct VisitsListTemplate {
    visits: Vec<Visit>,
}

pub async fn list(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT v.id, a.name, ai.name, t.name, v.status, v.follow_up_state, v.created_at
             FROM visits v
             JOIN agents a ON v.agent_id = a.id
             JOIN ailments ai ON v.ailment_id = ai.id
             LEFT JOIN treatments t ON v.treatment_id = t.id
             ORDER BY v.created_at DESC"
        )
        .unwrap();
    let visits: Vec<Visit> = stmt
        .query_map([], |row| {
            Ok(Visit {
                id: row.get(0)?,
                agent_name: row.get(1)?,
                ailment_name: row.get(2)?,
                treatment_name: row.get(3)?,
                status: row.get(4)?,
                follow_up_state: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = VisitsListTemplate { visits };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
