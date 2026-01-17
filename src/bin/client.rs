use serde::Serialize;

#[derive(Serialize)]
struct NewTask {
    user_id: i32,
    task_name: String,
    description: Option<String>,
    status: String,
}

#[tokio::main]
async fn main() {
    let new_task = NewTask {
        user_id: 1, // Make sure user with ID 1 exists!
        task_name: "hello".to_string(),
        description: Some("Do this do that".to_string()),
        status: "completed".to_string(), // ✅ lowercase
    };

    let client = reqwest::Client::new();
    let response = client
        .post("http://127.0.0.1:3001/post_tasks")
        .json(&new_task)
        .send()
        .await
        .unwrap();

    println!("POST response: {:?}", response);
    println!("POST body: {}", response.text().await.unwrap());

    let response2 = client
        .get("http://127.0.0.1:3001/fetch_tasks")
        .send()
        .await
        .unwrap();

    println!("GET response: {:?}", response2);
    println!("GET body: {}", response2.text().await.unwrap());
}
