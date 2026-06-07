use reqwest;

#[tauri::command]
pub async fn download_binary() -> Result<String, String> {
    //todo check if the binary is alreadly installed or needs update
    let _client = reqwest
        ::get("https://github.com/").await
        .map_err(|e| e.to_string())?
        .text().await
        .map_err(|e| e.to_string())?; // need to validate if github is up considering Microslop nowdays
    println!("body = {_client:?}");

    return Ok(_client);
}
