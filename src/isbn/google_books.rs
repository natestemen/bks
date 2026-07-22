use serde::Deserialize;

use super::BookMetadata;

#[derive(Debug, Deserialize)]
struct VolumesResponse {
    items: Option<Vec<Item>>,
}

#[derive(Debug, Deserialize)]
struct Item {
    #[serde(rename = "volumeInfo")]
    volume_info: VolumeInfo,
}

#[derive(Debug, Deserialize)]
struct ImageLinks {
    thumbnail: Option<String>,
}

#[derive(Debug, Deserialize)]
struct VolumeInfo {
    title: Option<String>,
    authors: Option<Vec<String>>,
    publisher: Option<String>,
    #[serde(rename = "publishedDate")]
    published_date: Option<String>,
    description: Option<String>,
    #[serde(rename = "pageCount")]
    page_count: Option<i64>,
    #[serde(rename = "imageLinks")]
    image_links: Option<ImageLinks>,
}

pub async fn lookup(client: &reqwest::Client, isbn: &str) -> Option<BookMetadata> {
    let url = format!("https://www.googleapis.com/books/v1/volumes?q=isbn:{isbn}");
    let response = client.get(&url).send().await.ok()?;
    let body: VolumesResponse = response.json().await.ok()?;
    let volume_info = body.items?.into_iter().next()?.volume_info;

    let published_year = volume_info
        .published_date
        .as_ref()
        .and_then(|d| d.split('-').next())
        .and_then(|y| y.parse::<i64>().ok());

    Some(BookMetadata {
        title: volume_info.title,
        authors: volume_info.authors.map(|a| a.join(", ")),
        cover_image_url: volume_info.image_links.and_then(|i| i.thumbnail),
        publisher: volume_info.publisher,
        description: volume_info.description,
        page_count: volume_info.page_count,
        published_year,
    })
}
