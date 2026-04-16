use actix_web::{web, App, HttpResponse, HttpServer};
use askama::Template;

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
    println!("Starting AgentClinic on http://127.0.0.1:8080");
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(index))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
