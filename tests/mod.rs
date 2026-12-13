//! The readability checks in the editor's Checks panel.

use app::models::User;
use app::testing::with_module;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn readability_on() -> Application {
    with_module("readability", true).create()
}

fn readability_off() -> Application {
    with_module("readability", false).create()
}

async fn rules(app: &Application, body: String) -> laravel::Result<Vec<String>> {
    let editor = User::factory().editor().with_two_factor().create().await?;
    let response: Value = app
        .post("/admin/content-checks")
        .acting_as(&editor)
        .json(json!({ "title": "Notes", "body": body }))
        .await
        .assert_ok()
        .json();
    Ok(response["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| problem["rule"].as_str().unwrap().to_owned())
        .filter(|rule| rule.starts_with("readability-"))
        .collect())
}

fn sentence(words: usize) -> String {
    format!("{}.", vec!["word"; words].join(" "))
}

#[laravel::test(app = readability_on)]
async fn readability_1_a_short_clear_body_passes(app: Application) -> laravel::Result<()> {
    assert!(rules(&app, "A short page. It says one thing.".to_owned()).await?.is_empty());
    Ok(())
}

#[laravel::test(app = readability_on)]
async fn readability_1_long_sentences_and_paragraphs_are_flagged(app: Application) -> laravel::Result<()> {
    let body = format!("{}\n\n{}", sentence(40), vec![sentence(20); 8].join(" "));
    let found = rules(&app, body).await?;
    assert!(found.contains(&"readability-sentences".to_owned()));
    assert!(found.contains(&"readability-paragraphs".to_owned()));
    Ok(())
}

#[laravel::test(app = readability_on)]
async fn readability_1_a_long_body_needs_subheadings(app: Application) -> laravel::Result<()> {
    let paragraphs = vec![vec![sentence(20); 5].join(" "); 7].join("\n\n");
    assert!(rules(&app, paragraphs.clone()).await?.contains(&"readability-headings".to_owned()));
    let with_heading = format!("## Background\n\n{paragraphs}");
    assert!(!rules(&app, with_heading).await?.contains(&"readability-headings".to_owned()));
    Ok(())
}

#[laravel::test(app = readability_off)]
async fn readability_1_switched_off_it_checks_nothing(app: Application) -> laravel::Result<()> {
    assert!(rules(&app, sentence(60)).await?.is_empty());
    Ok(())
}
