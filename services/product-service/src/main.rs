use actix_web::{App, HttpServer, Responder, post, get};

#[get("/product")]
async fn index() -> impl Responder {
    "Hello world!"
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let bind_address = "0.0.0.0:8080";
    println!("Server running at http://{}", bind_address);

    HttpServer::new(|| App::new().service(index))
        .bind(bind_address)?
        .run()
        .await
}
