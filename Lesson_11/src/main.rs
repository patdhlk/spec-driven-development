mod db;
mod models;
mod routes;

use actix_web::{web, App, HttpResponse, HttpServer};
use askama::Template;
use std::sync::Mutex;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate;

async fn index() -> HttpResponse {
    let template = IndexTemplate;
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let conn = db::init_db("agentclinic.db").expect("Failed to initialize database");
    let db_data = web::Data::new(Mutex::new(conn));

    println!("Starting AgentClinic on http://127.0.0.1:8080");
    HttpServer::new(move || {
        App::new()
            .app_data(db_data.clone())
            .route("/", web::get().to(index))
            .route("/agents", web::get().to(routes::agents::list))
            .route("/agents/{id}", web::get().to(routes::agents::detail))
            .route("/ailments", web::get().to(routes::ailments::list))
            .route("/treatments", web::get().to(routes::treatments::list))
            .route("/visits", web::get().to(routes::visits::list))
            .route("/dashboard", web::get().to(routes::dashboard::index))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
