use std::path::Path;

// i see why the author went with `anyhow`
type YesOfCourse = dyn std::error::Error + Send + Sync + 'static;

async fn async_line_count(task_number: u32, path: &Path) -> Result<(), Box<YesOfCourse>> {
    use tokio::fs::File;
    use tokio::io::AsyncBufReadExt;
    use tokio::io::BufReader;

    let file = File::open(path).await?;
    let reader = BufReader::new(file);
    let mut lines = reader.lines();
    while let Some(line) = lines.next_line().await? {
        println!("{task_number}-task: {line}");
    }
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let path = Path::new("README.md");
    let _ = tokio::join!(
        tokio::spawn(async_line_count(1, path)),
        tokio::spawn(async_line_count(2, path)),
        tokio::spawn(async_line_count(3, path)),
    );
}
