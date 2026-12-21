#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentOpErrorKind {
    NotFound,
    Forbidden,
    BadRequest,
    Conflict,
    Internal,
}

#[derive(Debug, Clone)]
pub struct AgentOpError {
    kind: AgentOpErrorKind,
    code: &'static str,
    message: String,
    hint: Option<String>,
}

impl AgentOpError {
    fn new(kind: AgentOpErrorKind, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            code,
            message: message.into(),
            hint: None,
        }
    }

    pub fn not_found(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(AgentOpErrorKind::NotFound, code, message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(AgentOpErrorKind::Forbidden, "forbidden", message)
    }

    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(AgentOpErrorKind::BadRequest, code, message)
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(AgentOpErrorKind::Conflict, code, message)
    }

    /// Internal errors are logged server-side; clients receive a generic message.
    pub fn internal(detail: impl Into<String>) -> Self {
        eprintln!("[agent_ops] internal error: {}", detail.into());
        Self::new(
            AgentOpErrorKind::Internal,
            "internal_error",
            "internal server error",
        )
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn kind(&self) -> AgentOpErrorKind {
        self.kind
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn hint(&self) -> Option<&str> {
        self.hint.as_deref()
    }

    pub fn into_message(self) -> String {
        self.message
    }

    pub fn http_status(&self) -> (u16, &'static str) {
        match self.kind {
            AgentOpErrorKind::NotFound => (404, "Not Found"),
            AgentOpErrorKind::Forbidden => (403, "Forbidden"),
            AgentOpErrorKind::BadRequest => (400, "Bad Request"),
            AgentOpErrorKind::Conflict => (409, "Conflict"),
            AgentOpErrorKind::Internal => (500, "Internal Server Error"),
        }
    }
}

impl From<AgentOpError> for String {
    fn from(err: AgentOpError) -> Self {
        err.into_message()
    }
}

pub type OpResult<T> = Result<T, AgentOpError>;
