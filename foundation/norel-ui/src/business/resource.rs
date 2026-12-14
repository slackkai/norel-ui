//! Lightweight, optional, runtime-agnostic async resource state machines
//! ([`AsyncResource`] and [`PagedResource`]).
//!
//! Models `Idle`, `Loading`, `Ready`, `Empty`, and `Error` states with stale-while-revalidate
//! background refresh, latest-wins stale-response rejection, cancellation, retry tracking, and
//! mutation-epoch save/query consistency without binding to any HTTP client, DB, or Tokio runtime.

type EmptyCheckFn<T> = Box<dyn Fn(&T) -> bool>;

/// Monotonic token returned when starting a fetch so out-of-order, canceled, or pre-mutation
/// responses are cleanly ignored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RequestToken {
    id: u64,
    mutation_epoch: u64,
    keep_previous: bool,
}

impl RequestToken {
    pub(crate) const fn new(id: u64, mutation_epoch: u64, keep_previous: bool) -> Self {
        Self {
            id,
            mutation_epoch,
            keep_previous,
        }
    }

    #[must_use]
    pub const fn id(self) -> u64 {
        self.id
    }

    #[must_use]
    pub const fn mutation_epoch(self) -> u64 {
        self.mutation_epoch
    }

    pub(crate) const fn keep_previous(self) -> bool {
        self.keep_previous
    }
}

/// Lifecycle state of an [`AsyncResource`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResourceStatus {
    /// Never loaded yet.
    #[default]
    Idle,
    /// Initial load is in flight (no data available yet).
    Loading,
    /// Data loaded and non-empty (may simultaneously have `is_refreshing() == true`).
    Ready,
    /// Load succeeded with an empty dataset according to the optional `is_empty` predicate.
    Empty,
    /// Load failed with no cached data available (when cached data exists, status remains `Ready`
    /// while [`AsyncResource::error`] exposes the refresh failure).
    Error,
}

/// Result of calling [`AsyncResource::complete`] or [`PagedResource::complete_page`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceOutcome {
    /// Response applied and resource is now `Ready`.
    Applied,
    /// Response applied and matched the resource's empty predicate (`Empty`).
    AppliedEmpty,
    /// Request failed and error state was recorded.
    Failed,
    /// Response belonged to a canceled, superseded, or pre-mutation request and was discarded.
    IgnoredStale,
}

/// Pure-Rust async data resource managing load/refresh/retry/cancel/mutation-consistency states.
pub struct AsyncResource<T, E = String> {
    status: ResourceStatus,
    data: Option<T>,
    error: Option<E>,
    refreshing: bool,
    stale: bool,
    active_request: Option<RequestToken>,
    next_request_id: u64,
    mutation_epoch: u64,
    attempt_count: u32,
    is_empty_fn: Option<EmptyCheckFn<T>>,
}

impl<T, E> Default for AsyncResource<T, E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, E> AsyncResource<T, E> {
    /// Creates an [`ResourceStatus::Idle`] resource with no data.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            status: ResourceStatus::Idle,
            data: None,
            error: None,
            refreshing: false,
            stale: false,
            active_request: None,
            next_request_id: 1,
            mutation_epoch: 0,
            attempt_count: 0,
            is_empty_fn: None,
        }
    }

    /// Creates a resource pre-seeded with `initial` data in [`ResourceStatus::Ready`].
    #[must_use]
    pub fn ready(initial: T) -> Self {
        Self {
            status: ResourceStatus::Ready,
            data: Some(initial),
            ..Self::new()
        }
    }

    /// Registers a predicate that classifies successful responses as [`ResourceStatus::Empty`]
    /// (for example `Vec::is_empty`).
    #[must_use]
    pub fn with_empty_check(mut self, is_empty: impl Fn(&T) -> bool + 'static) -> Self {
        if let Some(ref data) = self.data {
            self.status = if is_empty(data) {
                ResourceStatus::Empty
            } else {
                ResourceStatus::Ready
            };
        }
        self.is_empty_fn = Some(Box::new(is_empty));
        self
    }

    #[must_use]
    pub const fn status(&self) -> ResourceStatus {
        self.status
    }

    #[must_use]
    pub const fn data(&self) -> Option<&T> {
        self.data.as_ref()
    }

    #[must_use]
    pub const fn error(&self) -> Option<&E> {
        self.error.as_ref()
    }

    #[must_use]
    pub const fn is_loading(&self) -> bool {
        matches!(self.status, ResourceStatus::Loading)
    }

    #[must_use]
    pub const fn is_refreshing(&self) -> bool {
        self.refreshing
    }

    #[must_use]
    pub const fn is_busy(&self) -> bool {
        self.is_loading() || self.refreshing
    }

    #[must_use]
    pub const fn is_stale(&self) -> bool {
        self.stale
    }

    #[must_use]
    pub const fn attempt_count(&self) -> u32 {
        self.attempt_count
    }

    #[must_use]
    pub const fn mutation_epoch(&self) -> u64 {
        self.mutation_epoch
    }

    #[must_use]
    pub const fn active_token(&self) -> Option<RequestToken> {
        self.active_request
    }

    /// Starts a fresh load, clearing previously cached data so the UI renders a loading state.
    /// Supersedes any older in-flight request (latest-wins).
    pub fn begin_load(&mut self) -> RequestToken {
        self.data = None;
        self.error = None;
        self.refreshing = false;
        self.status = ResourceStatus::Loading;
        self.issue_token(false)
    }

    /// Starts a background refresh while keeping any existing cached data visible
    /// (`stale-while-revalidate`). Falls back to [`ResourceStatus::Loading`] if no data exists yet.
    pub fn begin_refresh(&mut self) -> RequestToken {
        self.error = None;
        if self.data.is_some() {
            self.refreshing = true;
            self.issue_token(true)
        } else {
            self.refreshing = false;
            self.status = ResourceStatus::Loading;
            self.issue_token(false)
        }
    }

    /// Completes an async fetch started by [`Self::begin_load`] or [`Self::begin_refresh`].
    ///
    /// Responses belonging to canceled, superseded, or pre-mutation requests return
    /// [`ResourceOutcome::IgnoredStale`] without touching cached state.
    pub fn complete(&mut self, token: RequestToken, result: Result<T, E>) -> ResourceOutcome {
        let is_current =
            self.active_request == Some(token) && token.mutation_epoch == self.mutation_epoch;
        if !is_current {
            return ResourceOutcome::IgnoredStale;
        }
        self.active_request = None;
        self.refreshing = false;
        match result {
            Ok(value) => {
                let empty = self.is_empty_fn.as_ref().is_some_and(|f| f(&value));
                self.data = Some(value);
                self.error = None;
                self.stale = false;
                self.status = if empty {
                    ResourceStatus::Empty
                } else {
                    ResourceStatus::Ready
                };
                if empty {
                    ResourceOutcome::AppliedEmpty
                } else {
                    ResourceOutcome::Applied
                }
            }
            Err(err) => {
                self.error = Some(err);
                if !(token.keep_previous && self.data.is_some()) {
                    self.status = ResourceStatus::Error;
                }
                ResourceOutcome::Failed
            }
        }
    }

    /// Cancels any active request so its eventual completion will be ignored.
    pub fn cancel(&mut self) {
        self.active_request = None;
        self.refreshing = false;
        if matches!(self.status, ResourceStatus::Loading) {
            self.status = if self.data.is_some() {
                ResourceStatus::Ready
            } else {
                ResourceStatus::Idle
            };
        }
    }

    /// Marks cached data stale without clearing it (hinting callers to refresh).
    pub fn mark_stale(&mut self) {
        self.stale = true;
    }

    /// Replaces cached data locally (e.g. after a save) and bumps `mutation_epoch` so any older
    /// in-flight fetch started before this mutation can never overwrite the newer data.
    pub fn set_data(&mut self, value: T) {
        let empty = self.is_empty_fn.as_ref().is_some_and(|f| f(&value));
        self.data = Some(value);
        self.error = None;
        self.stale = false;
        self.refreshing = false;
        self.active_request = None;
        self.mutation_epoch = self.mutation_epoch.saturating_add(1);
        self.status = if empty {
            ResourceStatus::Empty
        } else {
            ResourceStatus::Ready
        };
    }

    /// Mutates cached data in place (e.g. upserting or deleting a saved record) and bumps
    /// `mutation_epoch` to prevent pre-save in-flight fetches from overwriting the update.
    pub fn mutate(&mut self, f: impl FnOnce(&mut T)) -> bool {
        let Some(data) = self.data.as_mut() else {
            return false;
        };
        f(data);
        let empty = self.is_empty_fn.as_ref().is_some_and(|check| check(data));
        self.error = None;
        self.stale = false;
        self.refreshing = false;
        self.active_request = None;
        self.mutation_epoch = self.mutation_epoch.saturating_add(1);
        self.status = if empty {
            ResourceStatus::Empty
        } else {
            ResourceStatus::Ready
        };
        true
    }

    /// Resets the resource back to [`ResourceStatus::Idle`], clearing data, errors, and active tokens.
    pub fn reset(&mut self) {
        self.status = ResourceStatus::Idle;
        self.data = None;
        self.error = None;
        self.refreshing = false;
        self.stale = false;
        self.active_request = None;
        self.mutation_epoch = self.mutation_epoch.saturating_add(1);
    }

    fn issue_token(&mut self, keep_previous: bool) -> RequestToken {
        let token = RequestToken {
            id: self.next_request_id,
            mutation_epoch: self.mutation_epoch,
            keep_previous,
        };
        self.next_request_id = self.next_request_id.saturating_add(1);
        self.attempt_count = self.attempt_count.saturating_add(1);
        self.active_request = Some(token);
        token
    }
}

#[cfg(test)]
#[path = "resource_tests.rs"]
mod tests;
