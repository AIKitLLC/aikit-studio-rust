use laravel::config::Section;

/// How session tokens are checked. WHY a section: the app must refuse to start without the
/// secret, rather than answer every request with 401.
#[derive(Clone, Section)]
pub struct SessionAuth {
    /// HS256 key shared with the old Worker (JWT_SECRET). Never logged.
    #[env("JWT_SECRET", required)]
    pub jwt_secret: String,
}
