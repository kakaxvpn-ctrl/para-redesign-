//! منحنی‌های حرکت با crate‌ی keyframe: همه‌ی زمان‌بندی‌های رابط از اینجا می‌آیند.
use keyframe::functions::{EaseInOutCubic, EaseOutCubic, EaseOutQuint};
use keyframe::{ease, ease_with_scaled_time};

/// شروع تند و پایان بسیار نرم؛ برای جابه‌جایی صفحه.
pub fn page(t: f32) -> f32 {
    ease(EaseOutQuint, 0.0, 1.0, t.clamp(0.0, 1.0))
}
/// رشد نوارها و ظاهر شدن ردیف‌ها.
pub fn grow(t: f32) -> f32 {
    ease(EaseOutCubic, 0.0, 1.0, t.clamp(0.0, 1.0))
}
/// رفت‌وبرگشت متقارن؛ برای محو شدن.
pub fn fade(t: f32) -> f32 {
    ease_with_scaled_time(EaseInOutCubic, 0.0, 1.0, t.clamp(0.0, 1.0), 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ends_are_exact() {
        for f in [page, grow, fade] {
            assert!(f(0.0).abs() < 1e-6 && (f(1.0) - 1.0).abs() < 1e-6);
            assert!(f(0.5) > 0.0 && f(0.5) < 1.0);
        }
    }
}
