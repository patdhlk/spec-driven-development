use actix_web::{test, web, App};
use askama::Template;
use actix_web::HttpResponse;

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

#[actix_web::test]
async fn test_index_returns_200() {
    let app = test::init_service(
        App::new().route("/", web::get().to(index))
    ).await;

    let req = test::TestRequest::get().uri("/").to_request();
    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn test_index_contains_agentclinic() {
    let app = test::init_service(
        App::new().route("/", web::get().to(index))
    ).await;

    let req = test::TestRequest::get().uri("/").to_request();
    let resp = test::call_and_read_body(&app, req).await;
    let body = String::from_utf8(resp.to_vec()).unwrap();

    assert!(body.contains("AgentClinic"));
    assert!(body.contains("Where AI agents come to heal"));
}
