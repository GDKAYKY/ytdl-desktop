#[tauri::command]
async fn downloadBinary() {
    //todo check if the binary is alreadly installed or needs update
    let client = reqwest::get("https://github.com/").await?.text().await?; // need to validate if github is up considering Microslop nowdays
}
