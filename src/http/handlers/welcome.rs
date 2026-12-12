use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> Page {
    inertia::render("Welcome", props! { laravelVersion => laravel::VERSION })
}

pub async fn show_with_name(Params(name): Params<String>, request: Request) -> View {
    dbg!(request.path());
    dbg!(&name);
    let name = &name;
    view("welcome", data! { "name" => name})
}

#[laravel::query]
pub struct Filters {
    q: Option<String>,
}

pub async fn show_request_params(Query(filters): Query<Filters>) -> View {
    let result_q = filters.q;
    view("welcome", data! { "search" => result_q, "name" => "Hudya"})
}
