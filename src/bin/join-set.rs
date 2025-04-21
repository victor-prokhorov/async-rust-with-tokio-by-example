use tokio::task::JoinSet;
use reqwest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_urls = vec![
        "https://jsonplaceholder.typicode.com/posts/1",
        "https://jsonplaceholder.typicode.com/posts/2",
        "https://jsonplaceholder.typicode.com/posts/3",
    ];
    // aggregate data that does not depend on each other:
    // * web crawling
    // * microservices agregation
    // * database sharding
    //
    // almost like `join!`                or `try_join!`
    //             wait for all branches     early return as first error occurred
    // but for the dynamic size, although also
    // concurent `JoinSet` will yield first
    // resovled, thus *NOT* preserve the order
    let mut tasks = JoinSet::new();
    for url in api_urls {
        tasks.spawn(async move {
            println!("Starting request to {url}");
            let response = reqwest::get(url).await?;
            let body = response.text().await?;
            println!("Completed request to {url}");
            Ok::<(String, String), reqwest::Error>((url.to_string(), body))
        });
    }
    let mut joined = Vec::new();
    // process faster futures as soon as their are driven to completion
    // without waiting for the slowest to be done
    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Ok((url, body))) => {
                println!("Received from {url}:\n{body} ");
                if body.contains("nihil") {
                    joined.push(url);
                }
            }
            Ok(Err(e)) => eprintln!("Request failed: {}", e),
            Err(e) => eprintln!("Task failed: {}", e),
        }
    }
    // after the loop we have processed all of the requests
    println!("Processed all entries");
    assert_eq!(joined.len(), 1);
    assert_eq!(joined[0], "https://jsonplaceholder.typicode.com/posts/2");
    Ok(())
}
