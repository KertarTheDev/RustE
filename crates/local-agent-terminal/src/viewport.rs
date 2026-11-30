//! Application-neutral vertical viewport state and scrollbar geometry.
//!
//! Callers supply monotonic time and validated integer dimensions. No timer,
//! renderer, TTY input, model or filesystem access is owned by this module.
//! Pi source references and MIT notice: NOTICE.md and LICENSES/Pi-reference.json.
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scrollbar {
    #[default]
    Hidden,
    Auto,
    Always,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overscroll {
    #[default]
    Chain,
    Contain,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub follow_end: bool,
    pub primary: bool,
    pub overscroll: Overscroll,
    pub scrollbar: Scrollbar,
    pub hide_delay: Duration,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            follow_end: false,
            primary: false,
            overscroll: Overscroll::Chain,
            scrollbar: Scrollbar::Hidden,
            hide_delay: Duration::from_secs(1),
        }
    }
}
/// Unconsumed movement is available for frontend-owned ancestor scroll routing.
/// `Contain` is metadata for that router, rather than an implicit second scroll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollResult {
    pub unconsumed: i64,
    pub changed: bool,
}
#[derive(Clone, Debug)]
pub struct Viewport {
    options: Options,
    scroll_top: usize,
    content_height: usize,
    viewport_height: usize,
    following_end: bool,
    follow_suppressed: bool,
    transient_visible: bool,
    active: bool,
    hide_deadline: Option<Duration>,
}
impl Default for Viewport {
    fn default() -> Self {
        Self::new(Options::default())
    }
}
impl Viewport {
    pub fn new(options: Options) -> Self {
        Self {
            following_end: options.follow_end,
            options,
            scroll_top: 0,
            content_height: 0,
            viewport_height: 0,
            follow_suppressed: false,
            transient_visible: false,
            active: false,
            hide_deadline: None,
        }
    }
    pub fn options(&self) -> Options {
        self.options
    }
    pub fn scroll_top(&self) -> usize {
        self.scroll_top
    }
    pub fn content_height(&self) -> usize {
        self.content_height
    }
    pub fn viewport_height(&self) -> usize {
        self.viewport_height
    }
    pub fn max_scroll_top(&self) -> usize {
        self.content_height.saturating_sub(self.viewport_height)
    }
    pub fn following_end(&self) -> bool {
        self.following_end
    }
    pub fn scrollbar(&self) -> Scrollbar {
        self.options.scrollbar
    }
    pub fn active(&self) -> bool {
        self.active
    }
    pub fn scrollbar_visible(&self) -> bool {
        match self.options.scrollbar {
            Scrollbar::Hidden => false,
            Scrollbar::Always => self.viewport_height > 0,
            Scrollbar::Auto => self.content_height > self.viewport_height && self.transient_visible,
        }
    }
    /// Always reserves one column when possible; auto overlays without reflow.
    pub fn content_width(&self, width: usize) -> usize {
        if self.options.scrollbar == Scrollbar::Always && width > 1 {
            width - 1
        } else {
            width
        }
    }
    fn hide_transient(&mut self) {
        self.transient_visible = false;
        self.hide_deadline = None;
    }
    fn activity(&mut self, now: Duration) {
        if self.options.scrollbar != Scrollbar::Auto || self.content_height <= self.viewport_height
        {
            return;
        }
        self.transient_visible = true;
        self.hide_deadline = if self.active {
            None
        } else {
            Some(now.saturating_add(self.options.hide_delay))
        };
    }
    /// Returns whether the trusted controller should request a repaint.
    pub fn set_scrollbar(&mut self, scrollbar: Scrollbar, now: Duration) -> bool {
        if scrollbar == self.options.scrollbar {
            return false;
        }
        self.options.scrollbar = scrollbar;
        if scrollbar != Scrollbar::Auto {
            self.hide_transient();
        } else if self.active {
            self.activity(now);
        }
        true
    }
    /// A frontend can hold auto visibility while the pointer hovers or drags.
    pub fn set_active(&mut self, active: bool, now: Duration) -> bool {
        if active == self.active {
            return false;
        }
        self.active = active;
        self.activity(now);
        true
    }
    /// Disable-follow pins this coordinate even when it is currently the end.
    pub fn scroll_to(&mut self, requested: usize, disable_follow: bool, now: Duration) -> bool {
        let max = self.max_scroll_top();
        let next = requested.min(max);
        let suppressed = disable_follow && next == max;
        let following = !suppressed && self.options.follow_end && next == max;
        if next == self.scroll_top
            && following == self.following_end
            && suppressed == self.follow_suppressed
        {
            return false;
        }
        let moved = next != self.scroll_top;
        self.scroll_top = next;
        self.following_end = following;
        self.follow_suppressed = suppressed;
        if moved {
            self.activity(now);
        }
        true
    }
    pub fn scroll_by(&mut self, lines: i64, now: Duration) -> ScrollResult {
        if lines == 0 {
            return ScrollResult {
                unconsumed: 0,
                changed: false,
            };
        }
        let max = self.max_scroll_top();
        let start = if self.following_end {
            max
        } else {
            self.scroll_top
        };
        let next = (start as i128 + i128::from(lines)).clamp(0, max as i128) as usize;
        // Clamping can only reduce the requested signed movement, so this fits.
        let moved = (next as i128 - start as i128) as i64;
        let was_following = self.following_end;
        self.scroll_top = next;
        self.following_end = self.options.follow_end && next == max;
        self.follow_suppressed = false;
        if moved != 0 {
            self.activity(now);
        }
        ScrollResult {
            unconsumed: lines - moved,
            changed: moved != 0 || self.following_end != was_following,
        }
    }
    pub fn scroll_to_start(&mut self, now: Duration) -> bool {
        let following = self.options.follow_end && self.content_height <= self.viewport_height;
        let changed = self.scroll_top != 0 || self.following_end != following;
        self.scroll_top = 0;
        self.following_end = following;
        self.follow_suppressed = false;
        if changed {
            self.activity(now);
        }
        changed
    }
    pub fn scroll_to_end(&mut self, now: Duration) -> bool {
        let next = self.max_scroll_top();
        let changed = self.scroll_top != next || self.following_end != self.options.follow_end;
        self.scroll_top = next;
        self.following_end = self.options.follow_end;
        self.follow_suppressed = false;
        if changed {
            self.activity(now);
        }
        changed
    }
    /// Layout itself is already part of a frame; it does not request another.
    pub fn update_layout(&mut self, content_height: usize, viewport_height: usize) {
        self.content_height = content_height;
        self.viewport_height = viewport_height;
        let max = self.max_scroll_top();
        self.scroll_top = if self.following_end {
            max
        } else {
            self.scroll_top.min(max)
        };
        if self.scroll_top < max {
            self.follow_suppressed = false;
        }
        if self.options.follow_end && self.scroll_top == max && !self.follow_suppressed {
            self.following_end = true;
        }
        if content_height <= viewport_height {
            self.hide_transient();
        }
    }
    /// Call from the host's existing update loop; no background timer is started.
    pub fn poll(&mut self, now: Duration) -> bool {
        if self.hide_deadline.is_none_or(|deadline| now < deadline) {
            return false;
        }
        self.hide_transient();
        true
    }
    /// Horizontal clipping excludes an invisible bar. Frontends clip its rows
    /// independently. Unrepresentable screen coordinates reject the geometry.
    pub fn geometry(
        &self,
        rect: Rect,
        clip: Rect,
        include_hidden_auto: bool,
    ) -> Option<ScrollbarGeometry> {
        if rect.width == 0 || rect.height == 0 {
            return None;
        }
        let reveal = include_hidden_auto
            && self.options.scrollbar == Scrollbar::Auto
            && self.content_height > rect.height;
        if !self.scrollbar_visible() && !reveal {
            return None;
        }
        let column = i64::try_from(i128::from(rect.x) + rect.width as i128 - 1).ok()?;
        if i128::from(column) < i128::from(clip.x)
            || i128::from(column) >= i128::from(clip.x) + clip.width as i128
        {
            return None;
        }
        let height = rect.height;
        let thumb_height = if self.content_height == 0 {
            height
        } else {
            rounded_area(height, self.content_height)
                .min(height as u128)
                .max(height.min(2) as u128) as usize
        };
        let max_scroll_top = self.content_height.saturating_sub(height);
        let offset = if max_scroll_top == 0 {
            0
        } else {
            rounded_scale(self.scroll_top, max_scroll_top, height - thumb_height)
        };
        let thumb_top = i64::try_from(i128::from(rect.y) + i128::try_from(offset).ok()?).ok()?;
        Some(ScrollbarGeometry {
            column,
            track_top: rect.y,
            track_height: height,
            thumb_top,
            thumb_height,
            max_scroll_top,
        })
    }
}
// Keep JavaScript's operation order inside its exact-integer operand range.
// Dividing before multiplication can fall just below a half-row boundary; an
// algebraically equivalent integer ratio would then change original behavior.
fn js_integer(value: usize) -> bool {
    value as u128 <= 9_007_199_254_740_991
}
fn rounded_area(height: usize, content: usize) -> u128 {
    if js_integer(height) && js_integer(content) {
        (height as f64 * height as f64 / content as f64).round() as u128
    } else {
        round_div(height as u128 * height as u128, content as u128)
    }
}
fn rounded_scale(part: usize, total: usize, scale: usize) -> u128 {
    if js_integer(part) && js_integer(total) && js_integer(scale) {
        (part as f64 / total as f64 * scale as f64).round() as u128
    } else {
        round_div(part as u128 * scale as u128, total as u128)
    }
}
/// Exact nonnegative half-up rounding, avoiding overflow of terminal products.
fn round_div(numerator: u128, denominator: u128) -> u128 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    quotient + u128::from(remainder >= denominator.div_ceil(2))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i64,
    pub y: i64,
    pub width: usize,
    pub height: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollbarCell {
    Track,
    Thumb,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollbarGeometry {
    pub column: i64,
    pub track_top: i64,
    pub track_height: usize,
    pub thumb_top: i64,
    pub thumb_height: usize,
    pub max_scroll_top: usize,
}
impl ScrollbarGeometry {
    /// Position a dragged thumb, or center it on a track click. The frontend
    /// supplies the original grab offset and routes the resulting scroll only.
    pub fn scroll_top_at(&self, pointer_y: i64, grab_offset: usize) -> usize {
        let travel = self.track_height.saturating_sub(self.thumb_height);
        if travel == 0 {
            return 0;
        }
        let offset = (i128::from(pointer_y) - i128::from(self.track_top) - grab_offset as i128)
            .clamp(0, travel as i128) as u128;
        rounded_scale(offset as usize, travel, self.max_scroll_top) as usize
    }
    pub fn cell_at(&self, row: i64) -> Option<ScrollbarCell> {
        let row = i128::from(row);
        if row < i128::from(self.track_top)
            || row >= i128::from(self.track_top) + self.track_height as i128
        {
            return None;
        }
        Some(
            if row >= i128::from(self.thumb_top)
                && row < i128::from(self.thumb_top) + self.thumb_height as i128
            {
                ScrollbarCell::Thumb
            } else {
                ScrollbarCell::Track
            },
        )
    }
}
#[cfg(test)]
mod tests;
