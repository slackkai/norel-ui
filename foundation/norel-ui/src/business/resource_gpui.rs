//! GPUI entity wrappers ([`ResourceState`] and [`PagedResourceState`]) driving
//! [`AsyncResource`] and [`PagedResource`] with automatic task cancellation on drop, debounce,
//! retry, and weak-entity lifecycle safety.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use gpui_kit::{Context, EventEmitter, Task};

use super::paged_resource::{PageSlice, PagedResource};
use super::resource::{AsyncResource, ResourceOutcome, ResourceStatus};

type BoxFutureResult<T, E> = Pin<Box<dyn Future<Output = Result<T, E>> + 'static>>;
type RetryFactory<T, E> = Box<dyn FnMut() -> BoxFutureResult<T, E>>;

/// Events emitted by [`ResourceState`] and [`PagedResourceState`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceEvent {
    Started,
    Updated,
    Failed,
    Cancelled,
}

/// GPUI entity driving an [`AsyncResource<T, E>`] with debounced latest-wins fetching, retry,
/// and automatic task cancellation when the entity or window is destroyed.
pub struct ResourceState<T, E = String> {
    resource: AsyncResource<T, E>,
    inflight: Option<Task<()>>,
    last_loader: Option<(bool, RetryFactory<T, E>)>,
}

impl<T: 'static, E: 'static> EventEmitter<ResourceEvent> for ResourceState<T, E> {}

impl<T: 'static, E: 'static> Default for ResourceState<T, E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: 'static, E: 'static> ResourceState<T, E> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            resource: AsyncResource::new(),
            inflight: None,
            last_loader: None,
        }
    }

    #[must_use]
    pub fn ready(initial: T) -> Self {
        Self {
            resource: AsyncResource::ready(initial),
            inflight: None,
            last_loader: None,
        }
    }

    #[must_use]
    pub fn with_empty_check(mut self, is_empty: impl Fn(&T) -> bool + 'static) -> Self {
        self.resource = self.resource.with_empty_check(is_empty);
        self
    }

    #[must_use]
    pub const fn resource(&self) -> &AsyncResource<T, E> {
        &self.resource
    }

    #[must_use]
    pub const fn status(&self) -> ResourceStatus {
        self.resource.status()
    }

    #[must_use]
    pub const fn data(&self) -> Option<&T> {
        self.resource.data()
    }

    #[must_use]
    pub const fn error(&self) -> Option<&E> {
        self.resource.error()
    }

    #[must_use]
    pub const fn is_loading(&self) -> bool {
        self.resource.is_loading()
    }

    #[must_use]
    pub const fn is_refreshing(&self) -> bool {
        self.resource.is_refreshing()
    }

    #[must_use]
    pub const fn is_busy(&self) -> bool {
        self.resource.is_busy()
    }

    /// Starts a fresh load (clearing previous data), cancelling any previous in-flight task.
    pub fn load<F, Fut>(&mut self, cx: &mut Context<Self>, loader: F)
    where
        F: FnMut() -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        self.run_fetch(Duration::ZERO, false, cx, loader);
    }

    /// Starts a background refresh keeping previous data visible while refreshing.
    pub fn refresh<F, Fut>(&mut self, cx: &mut Context<Self>, loader: F)
    where
        F: FnMut() -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        self.run_fetch(Duration::ZERO, true, cx, loader);
    }

    /// Starts a debounced fetch; calling again before `delay` elapses cancels the previous timer
    /// and in-flight task cleanly.
    pub fn fetch_debounced<F, Fut>(
        &mut self,
        delay: Duration,
        keep_previous: bool,
        cx: &mut Context<Self>,
        loader: F,
    ) where
        F: FnMut() -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        self.run_fetch(delay, keep_previous, cx, loader);
    }

    /// Re-runs the most recent loader registered via `load`, `refresh`, or `fetch_debounced`.
    pub fn retry(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((keep_previous, mut factory)) = self.last_loader.take() else {
            return false;
        };
        let fut = factory();
        self.last_loader = Some((keep_previous, factory));
        self.spawn_future(keep_previous, fut, cx);
        true
    }

    /// Cancels any active fetch or debounce timer immediately.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.inflight = None;
        self.resource.cancel();
        cx.emit(ResourceEvent::Cancelled);
        cx.notify();
    }

    /// Replaces cached data locally and invalidates any older in-flight fetch.
    pub fn set_data(&mut self, value: T, cx: &mut Context<Self>) {
        self.inflight = None;
        self.resource.set_data(value);
        cx.emit(ResourceEvent::Updated);
        cx.notify();
    }

    /// Mutates cached data locally (save <-> query consistency) and invalidates older fetches.
    pub fn mutate(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut T)) -> bool {
        self.inflight = None;
        let changed = self.resource.mutate(f);
        if changed {
            cx.emit(ResourceEvent::Updated);
            cx.notify();
        }
        changed
    }

    fn run_fetch<F, Fut>(
        &mut self,
        delay: Duration,
        keep_previous: bool,
        cx: &mut Context<Self>,
        mut loader: F,
    ) where
        F: FnMut() -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        let mut boxed: RetryFactory<T, E> = Box::new(move || Box::pin(loader()));
        if delay.is_zero() {
            let fut = boxed();
            self.last_loader = Some((keep_previous, boxed));
            self.spawn_future(keep_previous, fut, cx);
        } else {
            self.last_loader = Some((keep_previous, boxed));
            self.spawn_debounced(delay, keep_previous, cx);
        }
    }

    fn spawn_debounced(&mut self, delay: Duration, keep_previous: bool, cx: &mut Context<Self>) {
        let token = if keep_previous {
            self.resource.begin_refresh()
        } else {
            self.resource.begin_load()
        };
        cx.emit(ResourceEvent::Started);
        cx.notify();

        self.inflight = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let fut = this
                .update(cx, |state, _| {
                    if state.resource.active_token() != Some(token) {
                        return None;
                    }
                    state.last_loader.as_mut().map(|(_, factory)| factory())
                })
                .ok()
                .flatten();
            let Some(fut) = fut else {
                return;
            };
            let result = fut.await;
            let _ = this.update(cx, |state, cx| {
                state.finish_token(token, result, cx);
            });
        }));
    }

    fn spawn_future(
        &mut self,
        keep_previous: bool,
        fut: BoxFutureResult<T, E>,
        cx: &mut Context<Self>,
    ) {
        let token = if keep_previous {
            self.resource.begin_refresh()
        } else {
            self.resource.begin_load()
        };
        cx.emit(ResourceEvent::Started);
        cx.notify();

        self.inflight = Some(cx.spawn(async move |this, cx| {
            let result = fut.await;
            let _ = this.update(cx, |state, cx| {
                state.finish_token(token, result, cx);
            });
        }));
    }

    fn finish_token(
        &mut self,
        token: super::resource::RequestToken,
        result: Result<T, E>,
        cx: &mut Context<Self>,
    ) {
        match self.resource.complete(token, result) {
            ResourceOutcome::Applied | ResourceOutcome::AppliedEmpty => {
                self.inflight = None;
                cx.emit(ResourceEvent::Updated);
                cx.notify();
            }
            ResourceOutcome::Failed => {
                self.inflight = None;
                cx.emit(ResourceEvent::Failed);
                cx.notify();
            }
            ResourceOutcome::IgnoredStale => {}
        }
    }
}

/// GPUI entity driving a [`PagedResource<T, C, E>`] with automatic cancellation on drop.
pub struct PagedResourceState<T, C = usize, E = String> {
    paged: PagedResource<T, C, E>,
    inflight: Option<Task<()>>,
}

impl<T: 'static, C: 'static, E: 'static> EventEmitter<ResourceEvent>
    for PagedResourceState<T, C, E>
{
}

impl<T: 'static, C: 'static, E: 'static> Default for PagedResourceState<T, C, E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: 'static, C: 'static, E: 'static> PagedResourceState<T, C, E> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            paged: PagedResource::new(),
            inflight: None,
        }
    }

    #[must_use]
    pub const fn paged(&self) -> &PagedResource<T, C, E> {
        &self.paged
    }

    #[must_use]
    pub fn items(&self) -> &[T] {
        self.paged.items()
    }

    #[must_use]
    pub const fn status(&self) -> ResourceStatus {
        self.paged.status()
    }

    #[must_use]
    pub const fn has_more(&self) -> bool {
        self.paged.has_more()
    }

    #[must_use]
    pub const fn is_loading(&self) -> bool {
        self.paged.is_loading()
    }

    #[must_use]
    pub const fn is_refreshing(&self) -> bool {
        self.paged.is_refreshing()
    }

    #[must_use]
    pub const fn is_loading_more(&self) -> bool {
        self.paged.is_loading_more()
    }

    #[must_use]
    pub const fn error(&self) -> Option<&E> {
        self.paged.error()
    }

    /// Reloads from page 1 (optionally keeping existing items visible while refreshing).
    pub fn reload<Fut>(&mut self, keep_previous: bool, cx: &mut Context<Self>, fut: Fut)
    where
        Fut: Future<Output = Result<PageSlice<T, C>, E>> + 'static,
    {
        let token = self.paged.begin_reload(keep_previous);
        self.spawn_page(token, fut, cx);
    }

    /// Loads the next page if `has_more()` and idle; returns `false` if already busy or exhausted.
    pub fn load_more<F, Fut>(&mut self, cx: &mut Context<Self>, load_cursor: F) -> bool
    where
        C: Clone,
        F: FnOnce(C) -> Fut,
        Fut: Future<Output = Result<PageSlice<T, C>, E>> + 'static,
    {
        let Some((token, cursor)) = self.paged.begin_load_more() else {
            return false;
        };
        self.spawn_page(token, load_cursor(cursor), cx);
        true
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.inflight = None;
        self.paged.cancel();
        cx.emit(ResourceEvent::Cancelled);
        cx.notify();
    }

    pub fn mutate_items(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Vec<T>)) {
        self.inflight = None;
        self.paged.mutate_items(f);
        cx.emit(ResourceEvent::Updated);
        cx.notify();
    }

    fn spawn_page<Fut>(
        &mut self,
        token: super::resource::RequestToken,
        fut: Fut,
        cx: &mut Context<Self>,
    ) where
        Fut: Future<Output = Result<PageSlice<T, C>, E>> + 'static,
    {
        cx.emit(ResourceEvent::Started);
        cx.notify();
        self.inflight = Some(cx.spawn(async move |this, cx| {
            let result = fut.await;
            let _ = this.update(cx, |state, cx| {
                let outcome = state.paged.complete_page(token, result);
                match outcome {
                    ResourceOutcome::Applied | ResourceOutcome::AppliedEmpty => {
                        state.inflight = None;
                        cx.emit(ResourceEvent::Updated);
                        cx.notify();
                    }
                    ResourceOutcome::Failed => {
                        state.inflight = None;
                        cx.emit(ResourceEvent::Failed);
                        cx.notify();
                    }
                    ResourceOutcome::IgnoredStale => {}
                }
            });
        }));
    }
}
