use actix_files::Files;
use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let addr = "localhost:8080";
    println!("Serving counter example at http://{addr}");

    HttpServer::new(|| {
        App::new()
            .service(Files::new("/pkg", "./pkg"))
            .service(Files::new("/", "./examples/counter/static").index_file("index.html"))
    })
    .bind(addr)?
    .run()
    .await
}
