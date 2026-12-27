use rand::SeedableRng;
use rand::rngs::StdRng;
use retries_backoff::*;
use std::cell::RefCell;
use std::time::Duration;
use tokio::time::Instant;

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn policy() -> RetryPolicy {
    RetryPolicy {
        max_attempts: 5,
        base: ms(100),
        cap: ms(1000),
        budget: ms(60_000),
    }
}

/// Runs `retry` with prepared answers. Returns the result, and when each
/// attempt was made.
async fn play(
    policy: &RetryPolicy,
    seed: u64,
    answers: Vec<Result<u32, CallError>>,
) -> (Result<u32, CallError>, Vec<Duration>) {
    let start = Instant::now();
    let answers = RefCell::new(answers.into_iter());
    let times = RefCell::new(vec![]);
    let result = retry(policy, &mut StdRng::seed_from_u64(seed), || {
        times.borrow_mut().push(start.elapsed());
        let answer = answers.borrow_mut().next().expect("one attempt too many");
        async move { answer }
    })
    .await;
    (result, times.into_inner())
}

fn broken() -> Result<u32, CallError> {
    Err(CallError::Transient("timeout".into()))
}

#[test]
fn the_ceiling_doubles_up_to_the_cap() {
    let got: Vec<_> = (0..6).map(|n| policy().ceiling(n)).collect();
    assert_eq!(
        got,
        [ms(100), ms(200), ms(400), ms(800), ms(1000), ms(1000)]
    );
    for n in [31, 32, 63, 64, u32::MAX] {
        assert_eq!(
            policy().ceiling(n),
            ms(1000),
            "retry number {n} must not overflow"
        );
    }
}

#[test]
fn full_jitter_uses_the_whole_range() {
    let mut rng = StdRng::seed_from_u64(1);
    let delays: Vec<_> = (0..1000).map(|_| policy().delay(3, &mut rng)).collect();
    assert!(
        delays.iter().all(|d| *d <= ms(800)),
        "never longer than the ceiling"
    );
    for part in 0..8 {
        let hits = delays
            .iter()
            .filter(|d| (ms(part * 100)..ms(part * 100 + 100)).contains(d))
            .count();
        assert!(
            hits > 60,
            "only {hits} of 1000 waits are between {} and {} ms: clients come back in waves",
            part * 100,
            part * 100 + 100
        );
    }
    let nothing = RetryPolicy {
        base: Duration::ZERO,
        ..policy()
    };
    assert_eq!(
        nothing.delay(3, &mut rng),
        Duration::ZERO,
        "a base of zero is allowed"
    );
}

#[tokio::test(start_paused = true)]
async fn it_tries_until_it_works() {
    let (result, times) = play(&policy(), 7, vec![broken(), broken(), Ok(5)]).await;
    assert_eq!(result, Ok(5));
    assert_eq!(times.len(), 3);
    assert!(
        times[2] > Duration::ZERO,
        "it must wait between the attempts"
    );
    assert!(times[2] <= ms(302), "at most 100 ms and 200 ms: {times:?}");
}

#[tokio::test(start_paused = true)]
async fn it_stops_after_max_attempts_with_the_last_error() {
    let mut answers = vec![broken(); 4];
    answers.push(Err(CallError::Transient("the last one".into())));
    let start = Instant::now();
    let (result, times) = play(&policy(), 7, answers).await;
    assert_eq!(result, Err(CallError::Transient("the last one".into())));
    assert_eq!(times.len(), 5, "max_attempts counts the first attempt too");
    assert_eq!(start.elapsed(), times[4], "no sleep after the last attempt");

    let once = RetryPolicy {
        max_attempts: 1,
        ..policy()
    };
    assert_eq!(play(&once, 7, vec![broken()]).await.1.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn permanent_errors_are_not_repeated() {
    let wrong = Err(CallError::Permanent("wrong password".into()));
    let (result, times) = play(&policy(), 7, vec![wrong.clone()]).await;
    assert_eq!((result, times.len()), (wrong, 1));
}

#[tokio::test(start_paused = true)]
async fn it_waits_as_long_as_the_server_says_plus_jitter() {
    let limited = Err(CallError::RateLimited {
        retry_after: ms(5000),
    });
    let mut moments = std::collections::HashSet::new();
    for seed in 0..10 {
        let (result, times) = play(&policy(), seed, vec![limited.clone(), Ok(1)]).await;
        assert_eq!(result, Ok(1));
        assert!(times[1] >= ms(5000), "too early: {:?}", times[1]);
        assert!(times[1] <= ms(5101), "too late: {:?}", times[1]);
        moments.insert(times[1]);
    }
    assert!(
        moments.len() > 5,
        "all clients come back at the same moment, so the server is flooded again: {moments:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn it_gives_up_when_the_wait_would_be_too_long() {
    let short = RetryPolicy {
        budget: ms(3000),
        ..policy()
    };
    let limited = Err(CallError::RateLimited {
        retry_after: ms(5000),
    });
    let start = Instant::now();
    let (result, times) = play(&short, 7, vec![limited.clone()]).await;
    assert_eq!((result, times.len()), (limited, 1));
    assert_eq!(
        start.elapsed(),
        Duration::ZERO,
        "it slept although the budget was already lost"
    );
}

#[tokio::test(start_paused = true)]
async fn slow_attempts_use_up_the_budget_too() {
    let policy = RetryPolicy {
        budget: ms(2500),
        max_attempts: 100,
        ..policy()
    };
    let attempts = RefCell::new(0);
    let start = Instant::now();
    let result: Result<(), _> = retry(&policy, &mut StdRng::seed_from_u64(3), || {
        *attempts.borrow_mut() += 1;
        async {
            tokio::time::sleep(ms(1000)).await;
            Err(CallError::Transient("timeout".into()))
        }
    })
    .await;
    assert!(result.is_err());
    assert!(
        *attempts.borrow() <= 3,
        "{} attempts of 1 s each in a budget of 2.5 s",
        attempts.borrow()
    );
    assert!(start.elapsed() <= ms(3500));
}
