use actix_files::Files;
use actix_web::{App, HttpServer};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let addr = "localhost:8080";
    println!("Serving at http://{addr}...");

    HttpServer::new(|| {
        App::new()
            .service(Files::new("/", ".").index_file("index.html"))
    })
    .bind(addr)?
    .run()
    .await
}
