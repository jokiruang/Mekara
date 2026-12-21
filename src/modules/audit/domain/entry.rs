use std::collections::BTreeMap;

use super::action::Action;

#[derive(Debug, Clone, PartialEq)]
pub struct Actor {
    pub id: u64,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Subject {
    pub kind: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RequestContext {
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActivityEntry {
    pub actor: Option<Actor>,
    pub action: Action,
    pub subject: Option<Subject>,
    pub reason: Option<String>,
    pub context: RequestContext,
    pub metadata: BTreeMap<String, String>,
}

impl ActivityEntry {
    pub fn new(action: Action) -> Self {
        Self {
            actor: None,
            action,
            subject: None,
            reason: None,
            context: RequestContext::default(),
            metadata: BTreeMap::new(),
        }
    }

    pub fn by(mut self, actor: Actor) -> Self {
        self.actor = Some(actor);
        self
    }

    pub fn on(mut self, kind: &str, id: impl ToString) -> Self {
        self.subject = Some(Subject {
            kind: kind.to_string(),
            id: id.to_string(),
        });
        self
    }

    pub fn because(mut self, reason: &str) -> Self {
        self.reason = Some(reason.trim().to_string());
        self
    }

    pub fn from_request(mut self, context: RequestContext) -> Self {
        self.context = context;
        self
    }

    pub fn with(mut self, key: &str, value: impl ToString) -> Self {
        self.metadata.insert(key.to_string(), value.to_string());
        self
    }

    pub fn has_reason(&self) -> bool {
        self.reason.as_deref().is_some_and(|r| !r.is_empty())
    }
}
