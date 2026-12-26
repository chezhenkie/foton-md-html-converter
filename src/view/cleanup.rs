use std::io;
use std::path::Path;
use std::time::Duration;

use super::{RemoveFn, SleepFn};

pub const CLEANUP_ATTEMPTS: usize = 5;
pub const CLEANUP_RETRY_DELAY: Duration = Duration::from_millis(200);

pub fn remove_with_retries(path: &Path, remove: &RemoveFn, sleep: &SleepFn) {
    for attempt in 1..=CLEANUP_ATTEMPTS {
        match remove(path) {
            Ok(()) => return,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return,
            Err(_) if attempt < CLEANUP_ATTEMPTS => sleep(CLEANUP_RETRY_DELAY),
            Err(_) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn succeeds_first_attempt_without_sleeping() {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let sleeps = Rc::new(RefCell::new(Vec::new()));
        let remove_calls = Rc::clone(&calls);
        let remove: RemoveFn = Box::new(move |path| {
            remove_calls.borrow_mut().push(path.to_path_buf());
            Ok(())
        });
        let sleep_calls = Rc::clone(&sleeps);
        let sleep: SleepFn = Box::new(move |d| sleep_calls.borrow_mut().push(d));

        remove_with_retries(Path::new("/tmp/x.html"), &remove, &sleep);

        assert_eq!(calls.borrow().len(), 1);
        assert!(sleeps.borrow().is_empty());
    }

    #[test]
    fn not_found_stops_without_sleeping() {
        let calls = Rc::new(RefCell::new(0usize));
        let sleeps = Rc::new(RefCell::new(Vec::new()));
        let remove_calls = Rc::clone(&calls);
        let remove: RemoveFn = Box::new(move |_| {
            *remove_calls.borrow_mut() += 1;
            Err(io::Error::new(io::ErrorKind::NotFound, "gone"))
        });
        let sleep_calls = Rc::clone(&sleeps);
        let sleep: SleepFn = Box::new(move |d| sleep_calls.borrow_mut().push(d));

        remove_with_retries(Path::new("/tmp/x.html"), &remove, &sleep);

        assert_eq!(*calls.borrow(), 1);
        assert!(sleeps.borrow().is_empty());
    }

    #[test]
    fn retries_then_gives_up_after_five_attempts() {
        let calls = Rc::new(RefCell::new(0usize));
        let sleeps = Rc::new(RefCell::new(Vec::new()));
        let remove_calls = Rc::clone(&calls);
        let remove: RemoveFn = Box::new(move |_| {
            *remove_calls.borrow_mut() += 1;
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "locked"))
        });
        let sleep_calls = Rc::clone(&sleeps);
        let sleep: SleepFn = Box::new(move |d| sleep_calls.borrow_mut().push(d));

        remove_with_retries(Path::new("/tmp/x.html"), &remove, &sleep);

        assert_eq!(*calls.borrow(), CLEANUP_ATTEMPTS);
        assert_eq!(
            *sleeps.borrow(),
            vec![CLEANUP_RETRY_DELAY; CLEANUP_ATTEMPTS - 1]
        );
    }

    #[test]
    fn succeeds_on_third_attempt() {
        let calls = Rc::new(RefCell::new(0usize));
        let sleeps = Rc::new(RefCell::new(Vec::new()));
        let remove_calls = Rc::clone(&calls);
        let remove: RemoveFn = Box::new(move |_| {
            let mut n = remove_calls.borrow_mut();
            *n += 1;
            if *n < 3 {
                Err(io::Error::new(io::ErrorKind::PermissionDenied, "locked"))
            } else {
                Ok(())
            }
        });
        let sleep_calls = Rc::clone(&sleeps);
        let sleep: SleepFn = Box::new(move |d| sleep_calls.borrow_mut().push(d));

        remove_with_retries(Path::new("/tmp/x.html"), &remove, &sleep);

        assert_eq!(*calls.borrow(), 3);
        assert_eq!(
            *sleeps.borrow(),
            vec![CLEANUP_RETRY_DELAY, CLEANUP_RETRY_DELAY]
        );
    }
}
