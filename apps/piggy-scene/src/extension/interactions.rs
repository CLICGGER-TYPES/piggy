//! Furniture actions shared by actors and the scene renderer.
use super::{effects, play::PigActivity, *};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interaction {
    Sit,
    Nap,
    Surf,
    Refresh,
    FeedFish,
    Admire,
    CycleLight,
    ToggleBubbles,
    ToggleLight,
    Water,
    Read,
    Relax,
}

impl Kind {
    pub fn interaction(self) -> Interaction {
        use self::Interaction::*;
        use Kind::*;
        match self {
            Sofa | Bench | Chair | Armchair | Pouf => Sit,
            Bed => Nap,
            Desk => Surf,
            Tea | Bistro | Umbrella | Fridge | Range | Sink | Cupboard | CoffeeCart => Refresh,
            Aquarium => FeedFish,
            AeroGlobe => CycleLight,
            Fountain | BubbleMachine => ToggleBubbles,
            Lamp | MoonLamp | Lantern | Lights => ToggleLight,
            Flowers | Monstera | Citrus | Succulent | PlantStand | Cactus => Water,
            Shelf | Cabinet | Easel => Read,
            FloorMirror => Admire,
            Piano | Tv | RecordPlayer | Arcade | Pier => Relax,
            Rug | Runner | CheckRug | CloudRug => Relax,
        }
    }
}

impl Game {
    pub(super) fn interact(&mut self, actor: usize, prop: usize, started: f32) {
        use self::Interaction::*;
        let item = self.items()[prop];
        let mut action = item.kind.interaction();
        if actor != 0 && action == FeedFish {
            action = Admire;
        }
        let a = &mut self.actors[actor];
        let local = |y, z| item.center() + Quat::from_rotation_y(item.angle()) * vec3(0., y, z);
        a.activity = match action {
            Sit => PigActivity::Sitting {
                prop,
                seat_pos: if item.kind == Kind::Sofa {
                    local(0.585, 0.18)
                } else {
                    local(0.625, 0.06)
                },
                started,
            },
            Nap => PigActivity::Napping {
                prop,
                bed_pos: local(0.86, 0.08),
                started,
            },
            Surf => PigActivity::UsingDesk { prop, started },
            kind => PigActivity::PlayingWith {
                prop,
                kind,
                started,
            },
        };
        let state = self.effects.entry(prop).or_default();
        let line = match action {
            Sit if item.kind == Kind::Sofa => "🛋️ 窝在沙发里太惬意啦～",
            Sit => "🌿 坐下来吹吹风～",
            Nap => "💤 盖好被子小憩一会儿…",
            Surf => "💻 在复古电脑上冲浪听歌中～",
            Read if item.kind == Kind::Easel => "🎨 画一幅喜欢的风景～",
            Read => "📚 翻一本绘本看看",
            Refresh => match item.kind {
                Kind::Fridge => "🥛 冰箱里还有好多好吃的～",
                Kind::Range => "🍳 厨房里飘来香香的味道！",
                Kind::Sink => "🫧 洗洗手，清清爽爽～",
                Kind::Cupboard => "🍽️ 餐具收拾得整整齐齐。",
                Kind::CoffeeCart => "☕ 来一杯香浓咖啡～",
                _ => "🍹 冰爽汽水配阳光，满分！",
            },
            Admire if item.kind == Kind::FloorMirror => "✨ 照照镜子，整理一下仪容。",
            Admire => "🐠 小鱼在跟我打招呼呢～",
            FeedFish => {
                state.fed = Some(started);
                state.triggered = Some(started);
                "🐠 小鱼抢食游得好快！"
            }
            CycleLight => {
                state.color = (state.color + 1) % effects::GLOBE_COLORS.len();
                self.revision += 1;
                [
                    "🌐 切换成极光氛围灯啦！",
                    "🌐 切换成晴空蓝啦！",
                    "🌐 切换成翡翠绿啦！",
                    "🌐 切换成暖阳金啦！",
                ][state.color]
            }
            ToggleLight => {
                state.off = !state.off;
                self.revision += 1;
                if state.off {
                    "💡 关灯啦！"
                } else {
                    "💡 灯亮啦！"
                }
            }
            ToggleBubbles => {
                state.off = !state.off;
                state.triggered = (!state.off).then_some(started);
                if state.off {
                    "🫧 让泡泡休息一会儿～"
                } else {
                    "🫧 满屋子都是彩虹水泡！"
                }
            }
            Water => {
                state.triggered = Some(started);
                "🌱 浇完水花朵开得更艳啦！"
            }
            Relax => match item.kind {
                Kind::Piano => "🎹 弹一段轻快的旋律～",
                Kind::Tv => "📺 找部喜欢的电影一起看～",
                Kind::RecordPlayer => "🎵 听着唱片慢慢放松～",
                Kind::Arcade => "🕹️ 来一局游戏放松一下～",
                kind if kind.is_rug() => "🧶 踩在软软的地毯上～",
                _ => "🌊 吹吹河风真惬意",
            },
        };
        a.say(line);
    }
}
