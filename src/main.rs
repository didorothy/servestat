use axum::{
    Router,
    extract::State,
    response::{Html, Result as AxumResult},
    routing,
};
use minijinja::{Environment, context};
use std::{env::current_exe, path::PathBuf, sync::Arc};

pub mod config;
pub mod services;

/**
 * The application state that can be passed to every axum handler.
 */
#[derive(Clone, Debug)]
pub struct AppState {
    jinja: Environment<'static>,
}

/**
 * Create a minijinja::Environment configured with the correct template directory.
 */
fn create_jinja_environment(template_dir: &PathBuf) -> Environment<'static> {
    let mut env = Environment::new();
    env.set_loader(minijinja::path_loader(template_dir));
    env
}

async fn hello_world(State(app_state): State<Arc<AppState>>) -> AxumResult<Html<String>> {
    let template = app_state.jinja.get_template("hello_world.html").unwrap();
    return AxumResult::Ok(Html(template.render(context! {}).unwrap()));
}

fn init_router(app_state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", routing::get(hello_world))
        .with_state(app_state)
}

#[tokio::main]
async fn main() {
    let exe_path = current_exe().unwrap(); // NOTE: we want to panic if we cannot get the current executable.
    let root_dir = exe_path.parent().unwrap();
    let template_dir = root_dir.join("templates");
    let app_state = Arc::new(AppState {
        jinja: create_jinja_environment(&template_dir),
    });
    let app = init_router(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
