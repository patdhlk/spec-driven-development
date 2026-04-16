use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::Treatment;

#[derive(Template)]
#[template(path = "treatments_list.html")]
struct TreatmentsListTemplate {
    treatments: Vec<Treatment>,
}

pub async fn list(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, name, description, target_ailments FROM treatments ORDER BY name")
        .unwrap();
    let treatments: Vec<Treatment> = stmt
        .query_map([], |row| {
            Ok(Treatment {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                target_ailments: row.get(3)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = TreatmentsListTemplate { treatments };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
