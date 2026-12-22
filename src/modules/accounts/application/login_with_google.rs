use super::{AccountsError, GoogleProfile, InvitationRepository, NewUser, UserRepository};
use crate::modules::accounts::domain::{Role, User};

pub struct LoginWithGoogle<'a, U, I> {
    users: &'a U,
    invitations: &'a I,
}

impl<'a, U: UserRepository, I: InvitationRepository> LoginWithGoogle<'a, U, I> {
    pub fn new(users: &'a U, invitations: &'a I) -> Self {
        Self { users, invitations }
    }

    pub async fn execute(&self, profile: GoogleProfile) -> Result<User, AccountsError> {
        let mut user = self.find_or_register(&profile).await?;

        if !user.can_login() {
            return Err(AccountsError::AccountNotActive);
        }

        if user.role == Role::User
            && let Some(invitation) = self.invitations.find_by_email(&user.email).await?
        {
            self.invitations.accept(invitation.id, user.id).await?;
            user.role = Role::Admin;
        }

        self.users.touch_last_login(user.id).await?;
        Ok(user)
    }

    async fn find_or_register(&self, profile: &GoogleProfile) -> Result<User, AccountsError> {
        // G3: cocokkan lewat ID Google dulu, bukan email.
        if let Some(user) = self.users.find_by_google_id(&profile.google_id).await? {
            return Ok(user);
        }

        let email = profile
            .verified_email
            .as_deref()
            .map(str::to_lowercase)
            .ok_or(AccountsError::EmailNotVerified)?;

        if let Some(user) = self.users.find_by_email(&email).await? {
            return match user.google_id {
                None => {
                    self.users.link_google(user.id, &profile.google_id).await?;
                    Ok(User {
                        google_id: Some(profile.google_id.clone()),
                        ..user
                    })
                }
                Some(_) => Err(AccountsError::GoogleAccountMismatch),
            };
        }

        self.users
            .create(NewUser {
                name: profile.name.clone().unwrap_or_else(|| email.clone()),
                email,
                google_id: profile.google_id.clone(),
                role: Role::User,
            })
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::modules::accounts::application::Invitation;
    use crate::modules::accounts::domain::AccountStatus;

    // ---------- Repository palsu ----------

    #[derive(Default)]
    struct FakeUsers {
        users: Mutex<Vec<User>>,
    }

    impl FakeUsers {
        fn with(users: Vec<User>) -> Self {
            Self {
                users: Mutex::new(users),
            }
        }

        fn count(&self) -> usize {
            self.users.lock().unwrap().len()
        }
    }

    impl UserRepository for FakeUsers {
        async fn find_by_google_id(&self, google_id: &str) -> Result<Option<User>, AccountsError> {
            let users = self.users.lock().unwrap();
            Ok(users
                .iter()
                .find(|u| u.google_id.as_deref() == Some(google_id))
                .cloned())
        }

        async fn find_by_email(&self, email: &str) -> Result<Option<User>, AccountsError> {
            let users = self.users.lock().unwrap();
            Ok(users.iter().find(|u| u.email == email).cloned())
        }

        async fn create(&self, new_user: NewUser) -> Result<User, AccountsError> {
            let mut users = self.users.lock().unwrap();
            let user = User {
                id: users.len() as u64 + 1,
                name: new_user.name,
                email: new_user.email,
                role: new_user.role,
                status: AccountStatus::Active,
                google_id: Some(new_user.google_id),
            };
            users.push(user.clone());
            Ok(user)
        }

        async fn link_google(&self, user_id: u64, google_id: &str) -> Result<(), AccountsError> {
            let mut users = self.users.lock().unwrap();
            if let Some(user) = users.iter_mut().find(|u| u.id == user_id) {
                user.google_id = Some(google_id.to_string());
            }
            Ok(())
        }

        async fn touch_last_login(&self, _user_id: u64) -> Result<(), AccountsError> {
            Ok(())
        }

        async fn set_role(&self, user_id: u64, role: Role) -> Result<(), AccountsError> {
            let mut users = self.users.lock().unwrap();
            if let Some(user) = users.iter_mut().find(|u| u.id == user_id) {
                user.role = role;
            }
            Ok(())
        }
    }

    #[derive(Default)]
    struct FakeInvitations {
        active: Mutex<Vec<Invitation>>,
        accepted: Mutex<Vec<(u64, u64)>>,
    }

    impl FakeInvitations {
        fn with_email(email: &str) -> Self {
            Self {
                active: Mutex::new(vec![Invitation {
                    id: 1,
                    email: email.to_string(),
                }]),
                accepted: Mutex::new(Vec::new()),
            }
        }
    }

    impl InvitationRepository for FakeInvitations {
        async fn find_by_email(&self, email: &str) -> Result<Option<Invitation>, AccountsError> {
            let active = self.active.lock().unwrap();
            Ok(active.iter().find(|i| i.email == email).map(|i| Invitation {
                id: i.id,
                email: i.email.clone(),
            }))
        }

        async fn accept(&self, invitation_id: u64, user_id: u64) -> Result<(), AccountsError> {
            self.active.lock().unwrap().retain(|i| i.id != invitation_id);
            self.accepted.lock().unwrap().push((invitation_id, user_id));
            Ok(())
        }

        async fn create(&self, _email: &str, _invited_by: u64) -> Result<Invitation, AccountsError> {
            unimplemented!()
        }

        async fn list_active(&self) -> Result<Vec<Invitation>, AccountsError> {
            unimplemented!()
        }

        async fn revoke(&self, _id: u64) -> Result<bool, AccountsError> {
            unimplemented!()
        }
    }

    // ---------- Helper ----------

    fn profile(google_id: &str, email: Option<&str>) -> GoogleProfile {
        GoogleProfile {
            google_id: google_id.to_string(),
            verified_email: email.map(str::to_string),
            name: Some("Siswa Tes".to_string()),
        }
    }

    fn existing(id: u64, email: &str, google_id: Option<&str>, status: AccountStatus) -> User {
        User {
            id,
            name: "Lama".into(),
            email: email.into(),
            role: Role::User,
            status,
            google_id: google_id.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn user_baru_dibuat_dengan_role_user() {
        let users = FakeUsers::default();
        let invitations = FakeInvitations::default();

        let user = LoginWithGoogle::new(&users, &invitations)
            .execute(profile("g-1", Some("Siswa@Gmail.com")))
            .await
            .unwrap();

        assert_eq!(user.role, Role::User);
        assert_eq!(user.email, "siswa@gmail.com");
        assert_eq!(users.count(), 1);
    }

    #[tokio::test]
    async fn email_belum_terverifikasi_ditolak() {
        let users = FakeUsers::default();
        let invitations = FakeInvitations::default();

        let result = LoginWithGoogle::new(&users, &invitations)
            .execute(profile("g-1", None))
            .await;

        assert!(matches!(result, Err(AccountsError::EmailNotVerified)));
        assert_eq!(users.count(), 0);
    }

    #[tokio::test]
    async fn email_dengan_undangan_aktif_jadi_admin() {
        let users = FakeUsers::default();
        let invitations = FakeInvitations::with_email("admin@gmail.com");

        let user = LoginWithGoogle::new(&users, &invitations)
            .execute(profile("g-1", Some("admin@gmail.com")))
            .await
            .unwrap();

        assert_eq!(user.role, Role::Admin);
        assert_eq!(invitations.accepted.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn akun_disuspend_ditolak() {
        let users = FakeUsers::with(vec![existing(1, "a@gmail.com", Some("g-1"), AccountStatus::Suspended)]);
        let invitations = FakeInvitations::default();

        let result = LoginWithGoogle::new(&users, &invitations)
            .execute(profile("g-1", Some("a@gmail.com")))
            .await;

        assert!(matches!(result, Err(AccountsError::AccountNotActive)));
    }

    #[tokio::test]
    async fn email_tertaut_google_lain_ditolak() {
        let users = FakeUsers::with(vec![existing(1, "a@gmail.com", Some("g-lama"), AccountStatus::Active)]);
        let invitations = FakeInvitations::default();

        let result = LoginWithGoogle::new(&users, &invitations)
            .execute(profile("g-baru", Some("a@gmail.com")))
            .await;

        assert!(matches!(result, Err(AccountsError::GoogleAccountMismatch)));
    }

    #[tokio::test]
    async fn login_kedua_tidak_membuat_user_ganda() {
        let users = FakeUsers::default();
        let invitations = FakeInvitations::default();
        let login = LoginWithGoogle::new(&users, &invitations);

        login.execute(profile("g-1", Some("a@gmail.com"))).await.unwrap();
        login.execute(profile("g-1", Some("a@gmail.com"))).await.unwrap();

        assert_eq!(users.count(), 1);
    }
}
