//! Shared tab activity badge and spinner presentation for the top tab strip.

use super::*;

/// The activity glyph sits in a square slot so its center does not move with glyph width.
const TAB_STATUS_ICON_SIDE: f32 = 24.0;
const TAB_STATUS_SYMBOL_PX: f32 = 14.0;

/// 事件 vs 状态：一个 tab 此刻该显示哪个静息徽章。
///
/// - `Done` 是**事件**——「回合完成了，你不在场」。你正看着这个 tab 时它没有
///   信息量了，还画一个点等于让用户去点掉自己刚亲眼看完的事，所以当前 tab
///   一律降回 `Idle`。
/// - 后台响铃补位到 `Done` 同理，只对非当前 tab 成立。`has_bell` 本身激活即清
///   （见 `TabMeta::has_bell`），这里再挡一次是因为清除发生在激活事件里，同一帧
///   内读到的可能还是旧值。
/// - 其余都是**状态**（转圈、等输入、等授权、失败），描述「此刻仍然如此」，你看
///   不看它都还成立，所以当前 tab 也照画。响铃补位的 `Idle` 前提保证了它不会
///   盖掉这些。
pub(super) fn resting_activity(
    activity: SidebarActivity,
    active: bool,
    has_bell: bool,
) -> SidebarActivity {
    match activity {
        SidebarActivity::Done | SidebarActivity::Completed if active => SidebarActivity::Idle,
        SidebarActivity::Idle if !active && has_bell => SidebarActivity::Done,
        other => other,
    }
}

impl NebulaWorkspace {
    pub(super) fn shell_status_label(
        tag: SharedString,
        family: SharedString,
        size_px: f32,
        color: gpui::Hsla,
    ) -> gpui::Div {
        // Keep short labels intrinsic and truncate long labels inside their lane.
        div()
            .max_w_full()
            .min_w_0()
            .truncate()
            .font_family(family)
            .text_size(px(size_px))
            .font_weight(FontWeight::NORMAL)
            .text_color(color)
            .child(tag)
    }

    pub(super) fn tab_status_slot(width: f32) -> gpui::Div {
        div().relative().w(px(width)).h_full().flex_shrink_0()
    }

    pub(super) fn tab_status_icon(icon: impl IntoElement) -> gpui::Div {
        h_flex()
            .size(px(TAB_STATUS_ICON_SIDE))
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .child(icon)
    }

    pub(super) fn tab_status_lane() -> gpui::Div {
        h_flex().absolute().inset_0().justify_center().items_center()
    }

    pub(super) fn tab_activity_badge(
        &self,
        activity: SidebarActivity,
        active: bool,
        cx: &Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let theme = cx.theme();
        let symbol = |name, color| {
            Icon::new(name).size(px(TAB_STATUS_SYMBOL_PX)).text_color(color).into_any_element()
        };
        Some(match activity {
            SidebarActivity::Idle => return None,
            SidebarActivity::Running => {
                let (track, head) = crate::gpui_shell::theme::sidebar_spinner_colors(cx, active);
                Self::spinner(self.spinner_phase, track, head, cx.weak_entity()).into_any_element()
            },
            SidebarActivity::Paused => symbol(IconName::Pause, theme.warning),
            SidebarActivity::Done => {
                div().size(px(7.0)).rounded_full().bg(theme.primary).into_any_element()
            },
            SidebarActivity::Completed => symbol(IconName::Check, theme.success),
            SidebarActivity::CommandFailed => symbol(IconName::TriangleAlert, theme.danger),
            SidebarActivity::WaitingInput => {
                Self::waiting_hand(13.0, theme.primary).into_any_element()
            },
            SidebarActivity::Attention => {
                Self::waiting_hand(13.0, theme.warning).into_any_element()
            },
            SidebarActivity::Failed => symbol(IconName::CircleX, theme.danger),
        })
    }

    /// 静态细轨道加 30% 的旋转弧。SVG 的缓存身份只含路径和像素尺寸，
    /// 每帧复用 alpha mask，仅更新矩阵；不重新生成路径或逐点混色。
    pub(super) fn spinner(
        phase: f32,
        track: gpui::Rgba,
        head: gpui::Rgba,
        workspace: gpui::WeakEntity<Self>,
    ) -> impl IntoElement {
        canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                // 两处 status 容器的 hover 都用 invisible()：GPUI 的 Hidden
                // 分支跳过子元素 paint，根本不会走到这里。折叠/滚动则由
                // 当前 content mask 裁定；不要改成仍会调用 paint 的 opacity(0)。
                if bounds.intersect(&window.content_mask().bounds).is_empty() {
                    return;
                }
                let _ = workspace.update(cx, |workspace, cx| {
                    workspace.spinner_visible.set(true);
                    workspace.arm_activity_spinner_frame(window, cx);
                });
                // SVG mask 按宽度等比栅格化；吸附后仍须保持物理像素正方形，
                // 否则 16×17 的边界会让实际 sprite 中心与旋转中心错开。
                let side = window.pixel_snap(bounds.size.width.min(bounds.size.height));
                let origin =
                    window.pixel_snap_point(bounds.center() - gpui::point(side / 2.0, side / 2.0));
                let bounds = Bounds::new(origin, size(side, side));
                let center = bounds.center();
                let scale = window.scale_factor();
                let transform = gpui::TransformationMatrix::unit()
                    .translate(center.scale(scale))
                    .rotate(gpui::radians(phase * std::f32::consts::TAU))
                    .translate(center.scale(-scale));
                for (path, matrix, color) in [
                    ("icons/nebula-spinner-track.svg", gpui::TransformationMatrix::unit(), track),
                    ("icons/nebula-spinner-arc.svg", transform, head),
                ] {
                    if let Err(error) =
                        window.paint_svg(bounds, path.into(), None, matrix, color.into(), cx)
                    {
                        log::warn!("cannot draw activity spinner: {error}");
                    }
                }
            },
        )
        .size(px(12.0))
    }

    /// 保留打包字体 U+F256 的开掌轮廓，用其墨迹边界居中。
    /// 原字形宽 866 units、advance 600；按文字排版会向右溢出且受基线影响。
    /// 等输入与授权/提问共用手掌，颜色继续表达严重度。
    pub(super) fn waiting_hand(size_px: f32, color: gpui::Hsla) -> impl IntoElement {
        gpui::svg()
            .path("icons/nebula-waiting-hand.svg")
            .size(px(size_px))
            .flex_shrink_0()
            .text_color(color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finished_dot_is_an_event_so_the_tab_you_are_watching_never_shows_it() {
        // 你正盯着 agent 跑完：那个点在你眼前亮起没有任何信息量。
        assert_eq!(resting_activity(SidebarActivity::Done, true, false), SidebarActivity::Idle);
        // 后台跑完才留痕。
        assert_eq!(resting_activity(SidebarActivity::Done, false, false), SidebarActivity::Done);
    }

    #[test]
    fn ongoing_states_show_on_the_active_tab_too() {
        // 状态描述「此刻仍然如此」，看不看都成立——当前 tab 一样要画。
        for state in [
            SidebarActivity::Running,
            SidebarActivity::Paused,
            SidebarActivity::WaitingInput,
            SidebarActivity::Attention,
            SidebarActivity::CommandFailed,
            SidebarActivity::Failed,
        ] {
            assert_eq!(resting_activity(state, true, false), state);
            assert_eq!(resting_activity(state, false, false), state);
            // 响铃补位只从 Idle 起跳，不能盖掉任何进行中的状态。
            assert_eq!(resting_activity(state, false, true), state);
        }
    }

    /// 对勾是「完成」的第一阶段，跟圆点同属事件：当前 tab 一律不画。命令失败
    /// 不是事件——看一眼不等于处理完了，所以它留在当前 tab 上。
    #[test]
    fn completion_flash_follows_the_same_unattended_rule_as_the_dot() {
        assert_eq!(
            resting_activity(SidebarActivity::Completed, true, false),
            SidebarActivity::Idle
        );
        assert_eq!(
            resting_activity(SidebarActivity::Completed, false, false),
            SidebarActivity::Completed
        );
        assert_eq!(
            resting_activity(SidebarActivity::CommandFailed, true, false),
            SidebarActivity::CommandFailed
        );
    }

    #[test]
    fn background_bell_stands_in_for_a_finish_mark_but_only_while_unattended() {
        assert_eq!(resting_activity(SidebarActivity::Idle, false, true), SidebarActivity::Done);
        assert_eq!(resting_activity(SidebarActivity::Idle, true, true), SidebarActivity::Idle);
        assert_eq!(resting_activity(SidebarActivity::Idle, false, false), SidebarActivity::Idle);
    }
}
