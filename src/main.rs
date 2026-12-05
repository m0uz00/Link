use actix_web::{get, App, HttpServer, Responder, web::Redirect, web, post};
use actix_web::HttpResponse;
use moka::sync::Cache;
use std::time::Duration;
use rand::distr::{Alphanumeric, SampleString};
use serde::{Deserialize};
use std::env::args;

struct AppState {
    cache: Cache<String, String>,
}

#[derive(Deserialize)]
struct NewLink {
    link: String,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let cache: Cache<String, String> = Cache::builder()
        .time_to_live(Duration::from_secs(86400))
        .build();

    let app_data = web::Data::new(AppState { cache });

    let args: Vec<String> = args().collect();
    let port: u16 = match args.len() {
        2 => args[1].parse().unwrap(),
        1 => 8662,
        _ => panic!("Invalid number of args!"),
    };
    HttpServer::new(move || {
        App::new()
            .app_data(app_data.clone())
            .service(index)
            .service(link)
            .service(add)
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}

#[get("/")]
async fn index() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(include_str!("../static/index.html"))
}

#[get("/{id}")]
async fn link(app_data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {

    let url = match from_id(app_data, String::from(path.into_inner())) {
        Ok(url) => url,
        Err(_) => return Redirect::to("/")
    };

    Redirect::to(url)
}

#[post("/add")]
async fn add(app_data: web::Data<AppState>, payload: web::Json<NewLink>) -> HttpResponse {
    let string = Alphanumeric.sample_string(&mut rand::rng(), 16);

    app_data.cache.insert(string.clone(), payload.link.clone());

    println!("{} -> {}", string, payload.link);
    HttpResponse::Ok().body(string)
}

fn from_id(app_data: web::Data<AppState>, id: String) -> Result<String, String> {
    match app_data.cache.get(&id) {
        Some(url) => return Ok(url),
        None => return Err(String::from("Invalid Id"))
    };
}
