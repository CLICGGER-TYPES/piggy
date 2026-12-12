use crate::*;
use gpui::prelude::*;
use piggy_core::items::{Item, use_label};

/// A compact tooltip for shelf and activity tiles.
#[derive(Clone)]
pub(super) struct Preview {
    title: String,
    lines: Vec<String>,
}

impl Preview {
    pub(super) fn new(title: String, lines: Vec<String>) -> Self {
        Self { title, lines }
    }

    pub(super) fn summary(icon: &str, label: &str, summary: impl Into<String>) -> Self {
        Self::new(format!("{icon} {label}"), vec![summary.into()])
    }

    pub(super) fn tooltip(self) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView {
        move |_, cx| cx.new(|_| self.clone()).into()
    }
}

impl gpui::Render for Preview {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let preview = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .px(px(12.))
            .py(px(10.))
            .w(px(244.).min(window.viewport_size().width - px(12.)))
            .rounded(px(16.))
            .border_2()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(rgb(theme::BG))
            .shadow(vec![theme::soft_shadow()])
            .text_color(rgb(theme::TEXT_BODY))
            .text_size(px(11.))
            .line_height(px(16.))
            .child(
                div()
                    .text_color(rgb(theme::TEXT))
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(12.))
                    .child(emoji_label(self.title.clone().into(), 13.)),
            )
            .children(
                self.lines
                    .iter()
                    .filter(|line| !line.is_empty())
                    .map(|line| div().w_full().child(line.clone())),
            );
        piggy_ui::juice::pop("hover-preview", preview)
    }
}

impl ShopShelf {
    fn summary(self) -> &'static str {
        match self {
            Self::Food => "给小猪补充饱食度",
            Self::Bath => "帮小猪洗澡，提升清洁度",
            Self::Toy => "陪小猪玩，提升心情",
            Self::Bait => "钓鱼时使用，提高稀有鱼的出现机会",
            Self::Medicine => "对症用药或调节体重",
            Self::Promotion => "查看晋升所需的道具",
        }
    }

    pub(super) fn preview(self, view: &PanelView, owned: Option<i64>) -> Preview {
        let count = match owned {
            None => format!("在售 {} 种", self.items().count()),
            Some(n) => format!("已持有 {n} 件"),
        };
        let mut lines = vec![format!("{count} · {}", self.summary())];
        if let Some(item) = view.needed_cure.as_deref().and_then(item_by_key)
            && self.contains(item.kind)
        {
            let n = view.owned_count(item.key);
            lines.push(if owned.is_some() && n == 0 {
                format!("需要{}，去商店补充吧", item.label)
            } else {
                format!("当前需要{} · 持有 ×{n}", item.label)
            });
        }
        if owned.is_some() && self == Self::Toy {
            lines.push("免费玩具可以反复使用".into());
        }
        Preview::new(format!("{} {}", self.emoji(), self.label()), lines)
    }
}

impl PanelView {
    pub(super) fn owned_count(&self, key: &str) -> i64 {
        self.inventory
            .iter()
            .find(|(k, _)| k == key)
            .map_or(0, |(_, n)| (*n).max(0))
    }

    pub(super) fn item_preview(&self, item: &Item, shop: bool) -> Preview {
        let count = self.owned_count(item.key);
        let mut lines = vec![if item.default {
            "免费 · 不消耗".into()
        } else if shop {
            format!("售价 {} 金币 · 持有 ×{count}", item.price)
        } else {
            format!("持有 ×{count}")
        }];
        for (label, value, delta) in [
            ("饱食", self.satiety, item.satiety),
            ("心情", self.happiness, item.happiness),
            ("清洁", self.cleanliness, item.cleanliness),
        ] {
            if delta != 0 {
                let before = i16::from(value);
                let after = (before + delta).clamp(0, 100);
                lines.push(format!(
                    "{label}   {before} → {after}   ({:+})",
                    after - before
                ));
            }
        }
        match item.kind {
            ItemKind::Medicine => {
                let target = if item.key == "baicaodan" {
                    "所有疾病"
                } else {
                    piggy_core::life::ILLNESS_CHAINS
                        .iter()
                        .flat_map(|c| c.stages)
                        .find(|s| s.cure_key == item.key)
                        .map_or("对应疾病", |s| s.name)
                };
                lines.push(format!("治疗 · {target}"));
                if self.needed_cure.as_deref() == Some(item.key) {
                    lines.push("当前需要".into());
                } else if self.illness.is_some() && item.key != "baicaodan" {
                    lines.push("不对症，吃错药会加重病情".into());
                }
            }
            ItemKind::Bait => {
                lines.push(format!("在钓鱼页使用 · 稀有度 +{}", bait_boost(item.key)))
            }
            ItemKind::Revive => lines.push("只在死亡时可用，复活并治好所有疾病。".into()),
            ItemKind::Promotion | ItemKind::Body => lines.push(use_label(item).into()),
            _ => {}
        }
        if shop && item.kind == ItemKind::Promotion && count > 0 {
            lines.push("已拥有 · 无需再买".into());
        } else if shop {
            lines.push(if self.coins >= item.price {
                format!("购买后放入背包 · 买后剩 {} 金币", self.coins - item.price)
            } else {
                format!("还差 {} 金币", item.price - self.coins)
            });
            lines.push(
                if self.coins < item.price {
                    "金币不足"
                } else if item.kind == ItemKind::Promotion {
                    "点一下购买"
                } else {
                    "点一下购买 · Shift + 单击批量购买"
                }
                .into(),
            );
        } else if item.kind != ItemKind::Bait {
            if !item.default && count > 0 {
                lines.push(format!("使用 1 个 · 剩余 {}", count - 1));
            }
            lines.push(
                if item.kind == ItemKind::Toy && self.satiety == 0 {
                    "太饿了，先吃点东西"
                } else if count > 1
                    && matches!(item.kind, ItemKind::Food | ItemKind::Bath | ItemKind::Toy)
                {
                    "点一下就用 · Shift + 单击批量使用"
                } else {
                    "点一下就用"
                }
                .into(),
            );
        }
        Preview::new(
            format!(
                "{} {} · {}",
                item.emoji,
                item.label,
                super::dex::item_kind_label(item.kind)
            ),
            lines,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn medicine_shelves_show_the_prescription_and_where_to_find_it() {
        let mut view = PiggyPanel::new().view;
        let key = piggy_core::life::ILLNESS_CHAINS[0].stages[0].cure_key;
        view.needed_cure = Some(key.into());
        view.inventory.clear();
        let shelf = ShopShelf::Medicine;
        let label = item_by_key(key).unwrap().label;
        assert!(shelf.preview(&view, None).lines[1].contains(label));
        assert!(shelf.preview(&view, Some(0)).lines[1].contains("去商店"));
        view.inventory.push((key.into(), 3));
        assert!(shelf.preview(&view, Some(3)).lines[1].contains("×3"));
        assert_eq!(ShopShelf::Food.preview(&view, None).lines.len(), 1);
    }

    #[test]
    fn extension_preview_tracks_installation_version_and_balance() {
        use super::super::extensions::extension_preview;
        use crate::runtime_3d::Stage;
        use piggy_core::extensions::{install, statuses};

        let mut save = NativeSave::empty();
        let bank = |save: &NativeSave| {
            statuses(save)
                .into_iter()
                .find(|entry| entry.key == "piggybank")
                .unwrap()
        };
        let offer = bank(&save);
        let preview = extension_preview(&offer, Stage::Closed);
        assert_eq!(preview.lines[0], offer.description);
        assert!(preview.lines[1].contains(offer.latest));
        assert!(preview.lines[1].contains("未安装"));
        install(&mut save, offer.key).unwrap();
        let installed = bank(&save);
        let preview = extension_preview(&installed, Stage::Closed);
        assert!(preview.lines[1].contains("已启用"));
        assert!(preview.lines[2].contains("100 存钱币"));
    }

    #[test]
    fn preview_caps_gains_and_identifies_the_prescribed_cure() {
        let mut view = PiggyPanel::new().view;
        view.satiety = 99;
        let apple = view.item_preview(item_by_key("apple").unwrap(), true);
        assert!(
            apple
                .lines
                .iter()
                .any(|line| line.contains("99 → 100   (+1)"))
        );
        let stage = piggy_core::life::ILLNESS_CHAINS[0].stages[0];
        view.needed_cure = Some(stage.cure_key.into());
        let cure = view.item_preview(item_by_key(stage.cure_key).unwrap(), false);
        assert!(cure.lines.iter().any(|line| line.contains(stage.name)));
        assert!(cure.lines.iter().any(|line| line == "当前需要"));
    }
}
