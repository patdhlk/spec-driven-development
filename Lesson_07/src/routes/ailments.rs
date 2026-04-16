use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::Ailment;

#[derive(Template)]
#[template(path = "ailments_list.html")]
struct AilmentsListTemplate {
    ailments: Vec<Ailment>,
}

pub async fn list(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, code, name, severity, description FROM ailments ORDER BY code")
        .unwrap();
    let ailments: Vec<Ailment> = stmt
        .query_map([], |row| {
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

    let template = AilmentsListTemplate { ailments };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
