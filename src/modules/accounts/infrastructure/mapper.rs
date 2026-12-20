use laravel::auth::social::Provider;

use super::models::User;
use crate::modules::accounts::domain::{self, DomainError};

impl TryFrom<&User> for domain::User {
    type Error = DomainError;

    fn try_from(model: &User) -> Result<Self, Self::Error> {
        let google_id = match &model.provider {
            Some(provider) if *provider == Provider::GOOGLE => model.provider_id.clone(),
            _ => None,
        };

        Ok(domain::User {
            id: model.id,
            name: model.name.clone(),
            email: model.email.clone(),
            role: model.role.parse()?,
            status: model.status.parse()?,
            google_id,
        })
    }
}
