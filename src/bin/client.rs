//! A native client calling the server functions through the code the
//! `#[get]` macro generates, so the URLs are built exactly as an app's are.

use dioxus_path_params_repro::{ItemId, echo, item, num};

#[tokio::main]
async fn main() {
    let port = std::env::var("REPRO_PORT").unwrap_or_else(|_| "38917".to_string());
    let url: &'static str = Box::leak(format!("http://127.0.0.1:{port}").into_boxed_str());
    dioxus::fullstack::set_server_url(url);

    println!("## 1. String path param: what was sent -> what the handler received\n");
    let mut wrong = 0;
    for sent in ["plain", "a b", "a/b", "a?b", "a#b", "100%", "a%2Fb"] {
        let (result, ok) = match echo(sent.to_string()).await {
            Ok(got) => (format!("Ok({got:?})"), got == sent),
            Err(e) => (format!("Err({e})"), false),
        };
        if !ok {
            wrong += 1;
        }
        let mark = if ok { "" } else { "   <-- not what was sent" };
        println!("{:>9} -> {result}{mark}", format!("{sent:?}"));
    }
    println!("\n{wrong} of 7 values did not arrive as sent.");

    println!("\n## 2. Display on the client, serde on the server\n");
    println!("u32 42                -> {:?}", num(42).await);
    println!(
        "ItemId {{ key: \"abc\" }} -> {:?}",
        item(ItemId {
            key: "abc".to_string()
        })
        .await
    );
}
