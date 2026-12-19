use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// The application the tests run: the shipped configuration, a database copy per test.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .refresh_database()
}
