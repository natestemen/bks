use serde::Deserialize;

use super::BookMetadata;

#[derive(Debug, Deserialize)]
struct AuthorName {
    name: String,
}

#[derive(Debug, Deserialize)]
struct PublisherName {
    name: String,
}

#[derive(Debug, Deserialize)]
struct Cover {
    medium: Option<String>,
    large: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenLibraryBook {
    title: Option<String>,
    authors: Option<Vec<AuthorName>>,
    publishers: Option<Vec<PublisherName>>,
    number_of_pages: Option<i64>,
    publish_date: Option<String>,
    cover: Option<Cover>,
}

pub async fn lookup(client: &reqwest::Client, isbn: &str) -> Option<BookMetadata> {
    let url =
        format!("https://openlibrary.org/api/books?bibkeys=ISBN:{isbn}&format=json&jscmd=data");
    let response = client.get(&url).send().await.ok()?;
    let body: serde_json::Value = response.json().await.ok()?;
    let entry = body.get(format!("ISBN:{isbn}"))?.clone();
    let book: OpenLibraryBook = serde_json::from_value(entry).ok()?;

    let published_year = book
        .publish_date
        .as_ref()
        .and_then(|d| d.split_whitespace().last())
        .and_then(|y| y.parse::<i64>().ok());

    Some(BookMetadata {
        title: book.title,
        authors: book
            .authors
            .map(|a| a.into_iter().map(|a| a.name).collect::<Vec<_>>().join(", ")),
        cover_image_url: book.cover.and_then(|c| c.large.or(c.medium)),
        publisher: book
            .publishers
            .and_then(|p| p.into_iter().next())
            .map(|p| p.name),
        description: None,
        page_count: book.number_of_pages,
        published_year,
    })
}
