use ports_adapters::{Mailer, Signup, SignupError, SignupService, SqliteUsers, StoreError, User, Users};
use rusqlite::Connection;

/// Another adapter for the same port. It is all that the core needs.
#[derive(Default)]
struct MemoryUsers {
    users: Vec<User>,
    broken: bool,
}

impl Users for MemoryUsers {
    fn add(&mut self, user: &User) -> Result<(), StoreError> {
        if self.broken {
            return Err(StoreError::Other("disk full at /var/db".into()));
        }
        if self.find(&user.email)?.is_some() {
            return Err(StoreError::EmailTaken);
        }
        self.users.push(user.clone());
        Ok(())
    }

    fn find(&self, email: &str) -> Result<Option<User>, StoreError> {
        Ok(self.users.iter().find(|u| u.email == email).cloned())
    }
}

#[derive(Default)]
struct FakeMailer {
    sent: Vec<(String, String)>,
    broken: bool,
}

impl Mailer for FakeMailer {
    fn send(&mut self, to: &str, text: &str) -> Result<(), String> {
        if self.broken {
            return Err("no connection".into());
        }
        self.sent.push((to.into(), text.into()));
        Ok(())
    }
}

fn service<U: Users>(users: U) -> SignupService<U, FakeMailer> {
    SignupService { users, mailer: FakeMailer::default() }
}

fn ada() -> User {
    User { email: "ada@example.org".into(), name: "Ada".into() }
}

#[test]
fn core_signs_up_and_welcomes() {
    let mut service = service(MemoryUsers::default());
    assert_eq!(service.sign_up(" Ada@Example.org ", "Ada"), Ok(Signup { user: ada(), welcomed: true }));
    assert_eq!(service.users.users, [ada()]);
    assert_eq!(service.mailer.sent, [("ada@example.org".to_string(), "Welcome, Ada!".to_string())]);
}

#[test]
fn core_checks_the_email() {
    let mut service = service(MemoryUsers::default());
    for bad in ["", "ada", "@example.org", "ada@", " @ "] {
        assert_eq!(service.sign_up(bad, "Ada"), Err(SignupError::InvalidEmail), "{bad:?}");
    }
    assert!(service.users.users.is_empty() && service.mailer.sent.is_empty());
}

#[test]
fn core_refuses_a_second_signup() {
    let mut service = service(MemoryUsers::default());
    service.sign_up("ada@example.org", "Ada").unwrap();
    assert_eq!(service.sign_up("ADA@example.org", "Eve"), Err(SignupError::EmailTaken));
    assert_eq!(service.mailer.sent.len(), 1, "no welcome for a failed signup");
}

#[test]
fn core_hides_technical_problems() {
    let mut service = service(MemoryUsers { broken: true, ..Default::default() });
    assert_eq!(service.sign_up("ada@example.org", "Ada"), Err(SignupError::TryAgainLater));
}

#[test]
fn core_survives_a_broken_mailer() {
    let mut service = service(MemoryUsers::default());
    service.mailer.broken = true;
    assert_eq!(service.sign_up("ada@example.org", "Ada"), Ok(Signup { user: ada(), welcomed: false }), "the user is stored already, so the signup worked");
}

fn sqlite() -> SqliteUsers {
    SqliteUsers::new(Connection::open_in_memory().unwrap()).unwrap()
}

#[test]
fn sqlite_stores_and_finds() {
    let mut users = sqlite();
    assert_eq!(users.find("ada@example.org"), Ok(None), "an unknown user is not an error");
    assert_eq!(users.add(&ada()), Ok(()));
    assert_eq!(users.find("ada@example.org"), Ok(Some(ada())));
    let quote = User { email: "o'neil@example.org".into(), name: "O'Neil".into() };
    assert_eq!(users.add(&quote), Ok(()), "use parameters (?1), don't glue values into the SQL");
    assert_eq!(users.find("o'neil@example.org"), Ok(Some(quote)));
}

#[test]
fn sqlite_translates_its_errors() {
    let mut users = sqlite();
    users.add(&ada()).unwrap();
    assert_eq!(users.add(&ada()), Err(StoreError::EmailTaken));
    let nameless = User { email: "new@example.org".into(), name: "".into() };
    assert!(matches!(users.add(&nameless), Err(StoreError::Other(_))), "this email is free. The rule for the name was violated");
}

#[test]
fn core_and_sqlite_together() {
    let mut service = service(sqlite());
    assert!(service.sign_up("Ada@example.org", "Ada").is_ok());
    assert_eq!(service.sign_up("ada@example.org", "Eve"), Err(SignupError::EmailTaken));
    assert_eq!(service.users.find("ada@example.org"), Ok(Some(ada())));
}
