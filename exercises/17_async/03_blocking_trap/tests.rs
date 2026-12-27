use std::sync::mpsc;
use std::time::Duration;

use blocking_trap::{RegisterError, User, register};

#[tokio::test]
async fn registers_a_user() {
    let user = register("ada", "correct horse", |p| format!("#{}#", p.len())).await;
    let expected = User { name: "ada".to_string(), password_hash: "#13#".to_string() };
    assert_eq!(user, Ok(expected));
}

#[tokio::test]
async fn short_passwords_are_not_even_hashed() {
    let result = register("ada", "secret", |_| panic!("hashed a password that is too short")).await;
    assert_eq!(result, Err(RegisterError::PasswordTooShort));
}

// `#[tokio::test]` uses a single thread, so blocking it stops everything.
#[tokio::test]
async fn other_tasks_run_while_the_password_is_hashed() {
    let (tx, rx) = mpsc::channel();
    // This hash is ready only after another task has done something.
    let slow_hash = move |_: &str| match rx.recv_timeout(Duration::from_secs(2)) {
        Ok(()) => "hashed".to_string(),
        Err(_) => "nobody else could run".to_string(),
    };
    let other_user = async {
        tokio::task::yield_now().await;
        let _ = tx.send(());
    };
    let (user, ()) = tokio::join!(register("ada", "correct horse", slow_hash), other_user);
    assert_eq!(
        user.unwrap().password_hash,
        "hashed",
        "the other task had to wait until the password was hashed: `register` blocks the thread"
    );
}

#[tokio::test]
async fn a_panic_becomes_an_error() {
    // On a task of its own, so that an escaping panic gives a clear message.
    let task = tokio::spawn(async {
        register("ada", "correct horse", |_| panic!("planned panic of the test")).await
    });
    let result = task.await.expect("the panic of `hash` reached the caller of `register`");
    assert_eq!(result, Err(RegisterError::HashFailed));
}
