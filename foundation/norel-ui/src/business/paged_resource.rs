//! Pure-Rust incremental pagination state machine ([`PagedResource`], [`PageSlice`]).

use super::resource::{RequestToken, ResourceOutcome, ResourceStatus};

/// One incremental page returned by a paginated host loader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageSlice<T, C = usize> {
    pub items: Vec<T>,
    pub next_cursor: Option<C>,
}

impl<T, C> PageSlice<T, C> {
    #[must_use]
    pub const fn new(items: Vec<T>, next_cursor: Option<C>) -> Self {
        Self { items, next_cursor }
    }
}

/// Pure-Rust incremental pagination state machine supporting reload (keeping previous items),
/// cursor-based `load_more`, stale-response rejection, and save-consistent local mutations.
#[derive(Clone, Debug)]
pub struct PagedResource<T, C = usize, E = String> {
    items: Vec<T>,
    status: ResourceStatus,
    next_cursor: Option<C>,
    refreshing: bool,
    loading_more: bool,
    error: Option<E>,
    active_request: Option<(RequestToken, bool)>,
    next_request_id: u64,
    mutation_epoch: u64,
}

impl<T, C, E> Default for PagedResource<T, C, E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, C, E> PagedResource<T, C, E> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            items: Vec::new(),
            status: ResourceStatus::Idle,
            next_cursor: None,
            refreshing: false,
            loading_more: false,
            error: None,
            active_request: None,
            next_request_id: 1,
            mutation_epoch: 0,
        }
    }

    #[must_use]
    pub fn items(&self) -> &[T] {
        &self.items
    }

    #[must_use]
    pub const fn status(&self) -> ResourceStatus {
        self.status
    }

    #[must_use]
    pub const fn next_cursor(&self) -> Option<&C> {
        self.next_cursor.as_ref()
    }

    #[must_use]
    pub const fn has_more(&self) -> bool {
        self.next_cursor.is_some()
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
    pub const fn is_loading_more(&self) -> bool {
        self.loading_more
    }

    #[must_use]
    pub const fn error(&self) -> Option<&E> {
        self.error.as_ref()
    }

    /// Starts reloading from the first page (optionally keeping previous items visible).
    pub fn begin_reload(&mut self, keep_previous: bool) -> RequestToken {
        self.error = None;
        self.loading_more = false;
        if keep_previous && !self.items.is_empty() {
            self.refreshing = true;
        } else {
            self.items.clear();
            self.next_cursor = None;
            self.refreshing = false;
            self.status = ResourceStatus::Loading;
        }
        let token = self.next_token(keep_previous);
        self.active_request = Some((token, false));
        token
    }

    /// Starts loading the next page using `next_cursor`, returning `None` if no more pages exist
    /// or a page load is already in flight.
    pub fn begin_load_more(&mut self) -> Option<(RequestToken, C)>
    where
        C: Clone,
    {
        if self.loading_more || self.refreshing || self.is_loading() {
            return None;
        }
        let cursor = self.next_cursor.clone()?;
        self.error = None;
        self.loading_more = true;
        let token = self.next_token(true);
        self.active_request = Some((token, true));
        Some((token, cursor))
    }

    /// Completes either a reload or a `load_more` page request.
    pub fn complete_page(
        &mut self,
        token: RequestToken,
        result: Result<PageSlice<T, C>, E>,
    ) -> ResourceOutcome {
        let Some((active, is_append)) = self.active_request else {
            return ResourceOutcome::IgnoredStale;
        };
        if active != token || token.mutation_epoch() != self.mutation_epoch {
            return ResourceOutcome::IgnoredStale;
        }
        self.active_request = None;
        self.refreshing = false;
        self.loading_more = false;
        match result {
            Ok(slice) => {
                if is_append {
                    self.items.extend(slice.items);
                } else {
                    self.items = slice.items;
                }
                self.next_cursor = slice.next_cursor;
                self.error = None;
                self.status = if self.items.is_empty() {
                    ResourceStatus::Empty
                } else {
                    ResourceStatus::Ready
                };
                if self.items.is_empty() {
                    ResourceOutcome::AppliedEmpty
                } else {
                    ResourceOutcome::Applied
                }
            }
            Err(err) => {
                self.error = Some(err);
                if !(token.keep_previous() && !self.items.is_empty()) {
                    self.status = ResourceStatus::Error;
                }
                ResourceOutcome::Failed
            }
        }
    }

    pub fn cancel(&mut self) {
        self.active_request = None;
        self.refreshing = false;
        self.loading_more = false;
        if matches!(self.status, ResourceStatus::Loading) {
            self.status = if self.items.is_empty() {
                ResourceStatus::Idle
            } else {
                ResourceStatus::Ready
            };
        }
    }

    /// Mutates loaded items locally and bumps `mutation_epoch` so stale fetches cannot clobber edits.
    pub fn mutate_items(&mut self, f: impl FnOnce(&mut Vec<T>)) {
        f(&mut self.items);
        self.active_request = None;
        self.refreshing = false;
        self.loading_more = false;
        self.mutation_epoch = self.mutation_epoch.saturating_add(1);
        self.status = if self.items.is_empty() {
            ResourceStatus::Empty
        } else {
            ResourceStatus::Ready
        };
    }

    fn next_token(&mut self, keep_previous: bool) -> RequestToken {
        let token = RequestToken::new(self.next_request_id, self.mutation_epoch, keep_previous);
        self.next_request_id = self.next_request_id.saturating_add(1);
        token
    }
}
