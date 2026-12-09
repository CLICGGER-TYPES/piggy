use crate::*;
use gpui::prelude::*;
use piggy_core::life;
use piggy_core::motion::PetMotionState;

const DEFAULT_NAME: &str = "团子";
const BOX_POKE_LINES: [&str; 2] = ["里面好像有东西…", "动了！再戳一下！"];

impl PanelView {
    pub(crate) fn needs_name(&self) -> bool {
        self.hatched && !self.onboarding_done
    }
}

impl PiggyPanel {
    pub(crate) fn update_early_life_route(&mut self, was_hatched: bool) {
        if self.view.needs_name() {
            self.route = Route::Onboarding;
        } else if self.route == Route::Onboarding || (was_hatched && !self.view.hatched) {
            self.route = Route::Home;
            self.onboarding_input = None;
            self.box_pokes = 0;
            self.desktop_feedback = None;
            self.desktop_celebration = None;
        }
    }

    pub(crate) fn box_prompt(&self) -> &'static str {
        const PROMPTS: [&str; 3] = ["👆 戳三下", "👆 再戳两下", "👆 再戳一下"];
        PROMPTS[usize::from(self.box_pokes)]
    }

    pub(crate) fn poke_box(&mut self) -> bool {
        if self.view.hatched {
            return false;
        }
        if let Some(&line) = BOX_POKE_LINES.get(usize::from(self.box_pokes)) {
            self.box_pokes += 1;
            let sound = sound::Effect::Poke(self.box_pokes);
            self.play_sound(sound);
            self.pet_reaction(PetMotionState::Speak, line, Some(sound));
            return false;
        }
        let result = self
            .save
            .clone()
            .ok_or_else(|| "找不到可以保存的位置".to_string())
            .and_then(|mut candidate| {
                life::hatch(&mut candidate, now_ms()).map_err(|error| error.zh().to_owned())?;
                let view = PanelView::from_native(&candidate);
                self.save_change(candidate, PendingChange::View(view))
            });
        match result {
            Ok(_) => {
                self.box_pokes = 0;
                self.notice = None;
                self.play_sound(sound::Effect::Hatch);
                self.pet_reaction(PetMotionState::Play, "哇——！", Some(sound::Effect::Hatch));
                true
            }
            Err(_) => {
                self.notice = Some("这次没打开，再戳一下试试。".into());
                self.pet_line(PetMotionState::Speak, "这次没打开，再戳一下试试。".into());
                false
            }
        }
    }

    pub(crate) fn poke_from_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.poke_box();
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
        if !self.view.hatched {
            cx.spawn(async move |this, cx| {
                Timer::after(Duration::from_secs(3)).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            })
            .detach();
        }
    }

    pub(crate) fn render_onboarding(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.onboarding_input.is_none() {
            let draft = self
                .save
                .as_ref()
                .and_then(|save| save.pig["onboardingName"].as_str())
                .unwrap_or_default()
                .to_owned();
            let input = cx.new(|cx| TextField::new(draft, "给小猪起个名字", Some(12), cx));
            window.focus(&input.read(cx).focus_handle(cx));
            self.onboarding_input = Some(input);
        }
        let input = self.onboarding_input.clone().expect("naming field");
        let mut content = panel_content()
            .items_center()
            .justify_center()
            .gap(px(9.))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter"
                    && !event.is_held
                    && this
                        .onboarding_input
                        .as_ref()
                        .is_some_and(|input| !input.read(cx).is_composing())
                {
                    cx.stop_propagation();
                    this.finish_onboarding(false, window, cx);
                }
            }))
            .child(self.pig_portrait(76.))
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT))
                    .child("新来的小猪，给它起个名字吧"),
            )
            .child(input)
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(
                        mini_button("name-confirm", "就叫这个", true)
                            .bg(rgb(0x6fb3a0))
                            .border_color(rgb(0x588e7d))
                            .text_color(rgb(0x2d463c))
                            .px(px(11.))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.finish_onboarding(false, window, cx)
                            })),
                    )
                    .child(
                        mini_button("name-default", "先叫团子", false)
                            .px(px(11.))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.finish_onboarding(true, window, cx)
                            })),
                    ),
            );
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
    }

    fn finish_onboarding(
        &mut self,
        use_default: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let typed = self
            .onboarding_input
            .as_ref()
            .map(|input| input.read(cx).content().trim());
        let name = typed
            .filter(|name| !use_default && !name.is_empty())
            .unwrap_or(DEFAULT_NAME);
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        update_onboarding_field(&mut candidate, name);
        let view = PanelView::from_native(&candidate);
        match self.save_change(candidate, PendingChange::View(view)) {
            Ok(_) => {
                self.notice = None;
                self.play_sound(sound::Effect::Click);
            }
            Err(_) => {
                self.notice = Some("名字还没保存，再试一次吧。".into());
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }
}
