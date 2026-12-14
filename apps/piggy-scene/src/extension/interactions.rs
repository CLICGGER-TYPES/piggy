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
    Shower,
    ToggleCurtains,
    ToggleFan,
    ToggleDevice,
    PlayMusic,
    PlayToy,
    UseAppliance,
}

impl Kind {
    pub fn interaction(self) -> Interaction {
        use self::Interaction::*;
        use Kind::*;
        match self {
            Sofa | Bench | Chair | Armchair | Pouf => Sit,
            Bed => Nap,
            Desk => Surf,
            Tea | Bistro | Umbrella | Sink | Cupboard => Refresh,
            Aquarium => FeedFish,
            AeroGlobe => CycleLight,
            Fountain | BubbleMachine => ToggleBubbles,
            Lamp | MoonLamp | Lantern | Lights => ToggleLight,
            Flowers | Monstera | Citrus | Succulent | PlantStand | Cactus => Water,
            Shelf | Cabinet | Easel => Read,
            FloorMirror => Admire,
            Piano => PlayMusic,
            Tv | RecordPlayer | Fridge | Range | CoffeeCart => ToggleDevice,
            Arcade => PlayToy,
            Pier => Relax,
            Rug | Runner | CheckRug | CloudRug => Relax,
            Kind::Shower => Interaction::Shower,
            Bathtub | Toilet | Vanity | TowelRail | Hamper => Refresh,
            Painting | PigPortrait | WallClock | PhotoFrame | Sculpture => Admire,
            Curtains => ToggleCurtains,
            HangingPlanter | Vase | Terrarium => Water,
            WindChime => Relax,
            CeilingLamp | Chandelier | PendantLamp | PaperLantern | StarProjector => ToggleLight,
            CeilingFan => ToggleFan,
            BookStack | WallShelf => Read,
            Guitar | DrumKit | Microphone => PlayMusic,
            Speaker | Radio | Projector => ToggleDevice,
            TrainSet | BuildingBlocks | ToyBox | PlushPig | Kite | Pinwheel => PlayToy,
            Washer | AirConditioner | Heater | Humidifier | VacuumRobot => ToggleDevice,
            Toaster => UseAppliance,
            Hammock | Telescope | ExerciseBike | PicnicBasket | Beanbag | Swing => Relax,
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
        if action == Shower {
            if self.effects.get(&prop).is_some_and(|state| state.running) {
                self.stop_shower(actor, started);
                self.actors[actor].say("🚿 关水啦，洗完澡清清爽爽！");
            } else {
                self.start_shower(actor, prop, started);
                self.actors[actor].say("🚿 水流哗啦啦，小猪洗澡中！");
            }
            return;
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
            Shower => unreachable!("showers are handled before regular interactions"),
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
            ToggleFan => {
                state.off = !state.off;
                self.revision += 1;
                if state.off {
                    "🌀 风扇和灯光都停下来啦。"
                } else {
                    "🌀 吊扇转起来，房间凉快了！"
                }
            }
            ToggleCurtains => {
                state.off = !state.off;
                self.revision += 1;
                if state.off {
                    "🪟 拉开窗帘，阳光进来啦！"
                } else {
                    "🪟 合上窗帘，房间安静下来。"
                }
            }
            ToggleDevice => {
                state.off = !state.off;
                state.triggered = Some(started);
                self.revision += 1;
                if state.off {
                    "🔌 设备已经关闭。"
                } else {
                    "🔌 设备启动啦！"
                }
            }
            PlayMusic => {
                state.triggered = Some(started);
                "🎵 演奏一段喜欢的旋律～"
            }
            PlayToy => {
                state.triggered = Some(started);
                "🧸 一起玩一会儿吧！"
            }
            UseAppliance => {
                state.off = !state.off;
                state.triggered = Some(started);
                self.revision += 1;
                if state.off {
                    "🍞 烤箱已经关闭。"
                } else {
                    "🍞 面包正在烤，香味出来啦！"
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
        state.triggered = Some(started);
        self.revision += 1;
        a.say(line);
    }

    pub(super) fn start_shower(&mut self, actor: usize, prop: usize, started: f32) {
        let item = self.items()[prop];
        let origin = item.center() + Quat::from_rotation_y(item.angle()) * vec3(0., 0.02, 0.36);
        self.effects.entry(prop).or_default().running = true;
        self.revision += 1;
        self.actors[actor].activity = PigActivity::Showering {
            prop,
            started,
            origin,
        };
    }

    pub(super) fn stop_shower(&mut self, actor: usize, _now: f32) {
        let prop = match self.actors.get(actor).map(|a| a.activity) {
            Some(PigActivity::Showering { prop, .. }) => Some(prop),
            _ => self
                .actors
                .iter()
                .find_map(|a| match a.activity {
                    PigActivity::Showering { prop, .. } => Some(prop),
                    _ => None,
                })
                .or_else(|| {
                    self.items().iter().enumerate().find_map(|(prop, item)| {
                        (item.kind == Kind::Shower
                            && self.effects.get(&prop).is_some_and(|state| state.running))
                        .then_some(prop)
                    })
                }),
        };
        let Some(prop) = prop else { return };
        if let Some(state) = self.effects.get_mut(&prop) {
            state.running = false;
        }
        for a in &mut self.actors {
            if matches!(a.activity, PigActivity::Showering { prop: active, .. } if active == prop) {
                a.feet = a.pos;
                a.activity = PigActivity::Free;
                a.say("🚿 洗好澡啦！");
            }
        }
        self.revision += 1;
    }

    pub(super) fn stop_shower_for_room_change(&mut self) {
        let active: Vec<usize> = self
            .items()
            .iter()
            .enumerate()
            .filter_map(|(i, item)| (item.kind == Kind::Shower).then_some(i))
            .collect();
        let mut changed = false;
        for prop in active {
            if let Some(state) = self.effects.get_mut(&prop)
                && state.running
            {
                state.running = false;
                changed = true;
            }
        }
        for actor in &mut self.actors {
            if matches!(actor.activity, PigActivity::Showering { .. }) {
                actor.feet = actor.pos;
                actor.activity = PigActivity::Free;
                changed = true;
            }
        }
        if changed {
            self.revision += 1;
        }
    }
}
