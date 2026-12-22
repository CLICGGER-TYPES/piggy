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
            Sofa | Bench | Chair | Armchair | Pouf | CornerSofa | BarStool | BedBench
            | SaunaBench => Sit,
            Bed | CanopyBed | PigBed => Nap,
            Desk | DrawingTable | GamingDesk => Surf,
            Tea | Bistro | Umbrella | Sink | Cupboard | Bathtub | Toilet | Vanity | TowelRail
            | Hamper => Refresh,
            Aquarium | AutoFeeder | SnackTower => FeedFish,
            AeroGlobe => CycleLight,
            Fountain | BubbleMachine | WaterFountain | MudSpa => ToggleBubbles,
            Lamp | MoonLamp | Lantern | Lights => ToggleLight,
            Flowers | Monstera | Citrus | Succulent | PlantStand | Cactus | Bonsai | CherryTree => {
                Water
            }
            Shelf | Easel | TrophyCase | Wardrobe | Dresser | ChestDrawers | CoatRack => Read,
            Cabinet => ToggleDevice,
            FloorMirror | Fireplace | SnowGlobe | ShipModel | Tapestry | BulletinBoard
            | BathCabinet => Admire,
            Piano | Harp | Synthesizer => PlayMusic,
            Tv | RecordPlayer | Fridge | Range | CoffeeCart | EspressoMachine | BakeryOven
            | MicrowaveRack | WaterDispenser | AirPurifier => ToggleDevice,
            Arcade | ClawMachine | Foosball | PigSlide | RockingHorse | Dollhouse => PlayToy,
            Pier | Tent | YogaMat => Relax,
            Rug | Runner | CheckRug | CloudRug | StarRug => Relax,
            Kind::Shower => Interaction::Shower,
            Painting | PigPortrait | WallClock | PhotoFrame | Sculpture | NeonSign | DiscoBall => {
                Admire
            }
            Curtains => ToggleCurtains,
            HangingPlanter | Vase | Terrarium => Water,
            WindChime => Relax,
            CeilingLamp | Chandelier | PendantLamp | PaperLantern | StarProjector => ToggleLight,
            CeilingFan | SkyMobile => ToggleFan,
            BookStack | WallShelf => Read,
            Guitar | DrumKit | Microphone => PlayMusic,
            Speaker | Radio | Projector => ToggleDevice,
            TrainSet | BuildingBlocks | ToyBox | PlushPig | Kite | Pinwheel => PlayToy,
            Washer | AirConditioner | Heater | Humidifier | VacuumRobot => ToggleDevice,
            Toaster | DiningTable | BarCounter | DessertCase | TeaCart | MenuBoard => UseAppliance,
            Hammock | Telescope | ExerciseBike | PicnicBasket | Beanbag | Swing | Gazebo
            | BbqGrill => Relax,
            Nightstand | FoldingScreen | KitchenIsland => Refresh,
            ScratchPost => Relax,
            Glb(key) => match key.interaction_code() {
                1 => Sit,
                2 => Nap,
                3 => ToggleLight,
                4 => ToggleDevice,
                _ => Relax,
            },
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
                // Rest on the quilt or cushion, clear of the raised pillows.
                // The card renderer accounts for tilt and breathing.
                bed_pos: match item.kind {
                    Kind::PigBed => local(0.24 + 0.18 / 2., 0.),
                    Kind::CanopyBed => local(0.55 + 0.22 / 2., 0.22),
                    Kind::Bed => local(0.803 + 0.103 / 2., 0.32),
                    Kind::Glb(key) => local(key.mattress_y(), 0.2),
                    _ => unreachable!("only beds support napping"),
                },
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
            Nap if item.kind == Kind::PigBed => "🐽 蜷进软软的猪猪窝垫，呼噜呼噜～",
            Nap if item.kind == Kind::CanopyBed => "👑 躲进纱幔里，做个甜甜的梦～",
            Nap => "💤 盖好被子小憩一会儿…",
            Surf => "💻 在复古电脑上冲浪听歌中～",
            Shower => unreachable!("showers are handled before regular interactions"),
            Read if item.kind == Kind::Easel => "🎨 画一幅喜欢的风景～",
            Read if item.kind == Kind::WallShelf => "🪴 挑一本壁架上的小书读读。",
            Read if item.kind == Kind::BookStack => "📚 这本故事书真有意思。",
            Read => "📚 翻一本绘本看看",
            Refresh => match item.kind {
                Kind::Sink | Kind::Vanity => "🫧 洗洗手、照照镜子，清清爽爽！",
                Kind::Bathtub => "🛁 泡个暖暖的澡，真舒服！",
                Kind::Toilet => "🚽 小猪方便好啦！",
                Kind::TowelRail => "🧺 把毛巾叠得整整齐齐。",
                Kind::Hamper => "🧺 把脏衣服放进篮子里。",
                Kind::Cupboard => "🍽️ 餐具收拾得整整齐齐。",
                Kind::Tea => "🍵 端起茶杯闻闻清香～",
                Kind::Bistro | Kind::Umbrella => "🍹 冰爽汽水配阳光，满分！",
                _ => "🧼 收拾好啦，整间屋子都清新起来！",
            },
            Admire if item.kind == Kind::FloorMirror => "✨ 照照镜子，整理一下仪容。",
            Admire if item.kind == Kind::Aquarium => "🐠 小鱼在跟我打招呼呢～",
            Admire if item.kind == Kind::PigPortrait => "🐷 这幅小猪肖像真可爱！",
            Admire if item.kind == Kind::Painting => "🖼️ 这片风景让人心情变好了。",
            Admire if item.kind == Kind::WallClock => "🕰️ 看看时间，指针还在滴答走呢。",
            Admire if item.kind == Kind::PhotoFrame => "📷 回忆里的时光真温暖。",
            Admire if item.kind == Kind::Sculpture => "🗿 每个小细节都雕得很漂亮。",
            Admire if item.kind == Kind::Fireplace => "🔥 壁炉暖烘烘的，烤烤小猪蹄～",
            Admire => "✨ 仔细看看这个小摆设。",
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
            ToggleDevice if item.kind == Kind::Cabinet => {
                state.off = !state.off;
                state.triggered = Some(started);
                self.revision += 1;
                if state.off {
                    "🗄️ 拉开抽屉，里面收纳得真整齐！"
                } else {
                    "🗄️ 抽屉都收回去了。"
                }
            }
            ToggleDevice => {
                state.off = !state.off;
                state.triggered = Some(started);
                self.revision += 1;
                match (item.kind, state.off) {
                    (Kind::Tv, true) => "📺 电视关掉啦，房间安静下来。",
                    (Kind::Tv, false) => "📺 打开电视，挑一部喜欢的电影！",
                    (Kind::RecordPlayer, true) => "🎵 唱片停下来啦。",
                    (Kind::RecordPlayer, false) => "🎵 唱片开始转动，音乐响起来！",
                    (Kind::Fridge, true) => "🧊 冰箱灯关掉啦。",
                    (Kind::Fridge, false) => "🧊 打开冰箱灯，看看有什么好吃的！",
                    (Kind::Range, true) => "🍳 炉火熄灭啦。",
                    (Kind::Range, false) => "🍳 炉灶点亮，开始准备晚餐！",
                    (Kind::CoffeeCart, true) => "☕ 咖啡机停止工作。",
                    (Kind::CoffeeCart, false) => "☕ 咖啡机启动，开始磨豆啦！",
                    (Kind::Speaker, true) => "🔊 音箱静下来啦。",
                    (Kind::Speaker, false) => "🔊 音箱播放起轻快的音乐！",
                    (Kind::Radio, true) => "📻 收音机关闭了。",
                    (Kind::Radio, false) => "📻 收音机调到喜欢的频道。",
                    (Kind::Projector, true) => "📽️ 投影仪关闭，光束收起来啦。",
                    (Kind::Projector, false) => "📽️ 投影仪亮起，准备播放画面！",
                    (Kind::Washer, true) => "🧺 洗衣机暂停，滚筒慢慢停下。",
                    (Kind::Washer, false) => "🧺 洗衣机启动，衣物开始翻滚！",
                    (Kind::AirConditioner, true) => "❄️ 空调停止送风。",
                    (Kind::AirConditioner, false) => "❄️ 空调送来一阵凉风！",
                    (Kind::Heater, true) => "♨️ 暖风机关闭啦。",
                    (Kind::Heater, false) => "♨️ 暖风机开始吹出暖风。",
                    (Kind::Humidifier, true) => "💧 加湿器停止喷雾。",
                    (Kind::Humidifier, false) => "💧 加湿器吐出轻柔水雾。",
                    (Kind::VacuumRobot, true) => "🤖 扫地机器人回到待机状态。",
                    (Kind::VacuumRobot, false) => "🤖 扫地机器人出发清扫地板！",
                    _ if state.off => "🔌 设备已经关闭。",
                    _ => "🔌 设备启动啦！",
                }
            }
            PlayMusic => {
                state.triggered = Some(started);
                match item.kind {
                    Kind::Piano => "🎹 弹一段喜欢的旋律～",
                    Kind::Guitar => "🎸 拨动琴弦，弹首轻快的小曲！",
                    Kind::DrumKit => "🥁 咚哒咚哒，打出一段节奏！",
                    Kind::Microphone => "🎤 对着麦克风唱一首歌！",
                    Kind::Harp => "🎼 轻拨竖琴，叮咚奏出星星的声音～",
                    _ => "🎵 演奏一段喜欢的旋律～",
                }
            }
            PlayToy => {
                state.triggered = Some(started);
                match item.kind {
                    Kind::Arcade => "🕹️ 投入一枚游戏币，开始闯关！",
                    Kind::ClawMachine => "🧸 摇摇爪子，夹一只软乎乎的小伙伴！",
                    Kind::PigSlide => "🛝 咻——顺着小猪滑梯滑下来啦！",
                    Kind::RockingHorse => "🐴 骑上木马摇呀摇，出发去冒险！",
                    Kind::TrainSet => "🚂 小火车绕着轨道开起来啦！",
                    Kind::BuildingBlocks => "🧱 再搭一块，城堡更高啦！",
                    Kind::ToyBox => "🧸 打开玩具箱挑个玩具！",
                    Kind::PlushPig => "🐷 抱抱软乎乎的小猪玩偶。",
                    Kind::Kite => "🪁 牵着风筝线，让它乘风飞起！",
                    Kind::Pinwheel => "🎏 吹口气，小风车转起来啦！",
                    _ => "🧸 一起玩一会儿吧！",
                }
            }
            UseAppliance => {
                state.off = if state.triggered.is_none() {
                    false
                } else {
                    !state.off
                };
                state.triggered = Some(started);
                self.revision += 1;
                match (item.kind, state.off) {
                    (Kind::DessertCase, true) => "🍰 甜品柜的灯关掉啦，点心乖乖休息。",
                    (Kind::DessertCase, false) => "🍰 打开甜品柜，草莓蛋糕香甜诱人！",
                    (Kind::BakeryOven, true) => "🥐 烘焙烤箱已经关闭。",
                    (Kind::BakeryOven, false) => "🥐 烤箱飘出刚出炉的面包香！",
                    _ if state.off => "🍞 烤箱已经关闭。",
                    _ => "🍞 面包正在烤，香味出来啦！",
                }
            }
            ToggleBubbles => {
                state.off = !state.off;
                state.triggered = (!state.off).then_some(started);
                match (item.kind, state.off) {
                    (Kind::MudSpa, true) => "🛁 泡泡澡桶歇一会儿，擦擦小鼻子～",
                    (Kind::MudSpa, false) => "🫧 跳进泡泡澡桶，咕嘟咕嘟洗香香！",
                    (_, true) => "🫧 让泡泡休息一会儿～",
                    _ => "🫧 满屋子都是彩虹水泡！",
                }
            }
            Water if item.kind == Kind::Vase => {
                state.triggered = Some(started);
                "🏺 给花瓶里的花添点水，花瓣精神起来啦！"
            }
            Water if item.kind == Kind::Terrarium => {
                state.triggered = Some(started);
                "🌿 给玻璃生态缸喷点水雾，小叶子亮晶晶！"
            }
            Water => {
                state.triggered = Some(started);
                "🌱 浇完水花朵开得更艳啦！"
            }
            Relax => match item.kind {
                Kind::Hammock => "🛏️ 躺进吊床里，轻轻摇一摇～",
                Kind::Telescope => "🔭 透过望远镜找找远处的星星！",
                Kind::ExerciseBike => "🚲 蹬几圈单车，活动活动身体！",
                Kind::PicnicBasket => "🧺 打开野餐篮，享受一份小点心。",
                Kind::Beanbag => "🪑 整个人陷进懒人沙发里～",
                Kind::Swing => "🎠 荡起秋千，风从耳边吹过！",
                Kind::Tent => "⛺ 钻进小帐篷，听风讲睡前故事～",
                Kind::BbqGrill => "🍖 烧烤炉滋滋作响，烤点蔬菜和玉米！",
                Kind::WindChime => "🎐 听风铃叮当响，清脆又好听。",
                Kind::Pier => "🎣 在钓鱼台边坐一会儿～",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naps_land_on_classic_and_cc0_mattresses_after_rotation() {
        use super::super::catalog::{FurnitureCatalog, FurnitureInteract};
        let catalog =
            FurnitureCatalog::from_json(include_str!("../../assets/furniture/catalog.json"))
                .unwrap();
        let mut beds = vec![
            (Kind::Bed, 0.8545, 0.32),
            (Kind::CanopyBed, 0.66, 0.22),
            (Kind::PigBed, 0.33, 0.),
        ];
        for entry in catalog
            .items()
            .iter()
            .filter(|e| e.interact == FurnitureInteract::Lie)
        {
            let mattress = match entry.id.as_str() {
                "pastel_living_bed_bunk" => 1.54,
                _ => match entry.series.as_str() {
                    "cozy_home" => 0.30,
                    "pastel_living" => 0.50,
                    "storybook_study" => 0.42,
                    _ => panic!("verify mattress height for {}", entry.id),
                },
            };
            beds.push((catalog.kind(entry).unwrap(), mattress, 0.2));
        }
        assert!(beds.len() >= 11);
        let mut game = Game::default();
        game.sync_actors();
        for (kind, height, offset) in beds {
            for turn in 0..4 {
                let bed = super::super::item(kind, 5, 5, turn);
                game.layouts.insert(SceneId::Loft, vec![bed]);
                game.interact(0, 0, 1.);
                let PigActivity::Napping { bed_pos, .. } = game.actors[0].activity else {
                    panic!("{kind:?} did not start a nap");
                };
                let local = Quat::from_rotation_y(-bed.angle()) * (bed_pos - bed.center());
                assert!(
                    local.abs_diff_eq(vec3(0., height, offset), 1e-5),
                    "{kind:?}: {local:?}"
                );
            }
        }
    }

    #[test]
    fn featured_furniture_has_its_own_interaction_feedback_and_pig_bed_posture() {
        let cases = [
            (Kind::PigBed, "🐽 蜷进软软的猪猪窝垫，呼噜呼噜～"),
            (Kind::MudSpa, "🛁 泡泡澡桶歇一会儿，擦擦小鼻子～"),
            (Kind::PigSlide, "🛝 咻——顺着小猪滑梯滑下来啦！"),
            (Kind::CanopyBed, "👑 躲进纱幔里，做个甜甜的梦～"),
            (Kind::Fireplace, "🔥 壁炉暖烘烘的，烤烤小猪蹄～"),
            (Kind::ClawMachine, "🧸 摇摇爪子，夹一只软乎乎的小伙伴！"),
            (Kind::DessertCase, "🍰 打开甜品柜，草莓蛋糕香甜诱人！"),
            (Kind::Tent, "⛺ 钻进小帐篷，听风讲睡前故事～"),
            (Kind::RockingHorse, "🐴 骑上木马摇呀摇，出发去冒险！"),
            (Kind::Harp, "🎼 轻拨竖琴，叮咚奏出星星的声音～"),
            (Kind::BbqGrill, "🍖 烧烤炉滋滋作响，烤点蔬菜和玉米！"),
        ];

        for (kind, expected) in cases {
            let mut game = Game::default();
            game.layouts
                .insert(SceneId::Loft, vec![super::super::item(kind, 10, 1, 0)]);
            game.grid = Grid::in_scene(SceneId::Loft, game.items());
            game.sync_actors();
            game.interact(0, 0, 1.);
            assert_eq!(game.actors[0].bubble(), Some(expected), "{kind:?}");
            if kind == Kind::PigBed {
                let PigActivity::Napping { bed_pos, .. } = game.actors[0].activity else {
                    panic!("PigBed should use the napping activity");
                };
                // The cushion is an ellipsoid centred at 0.24 with diameter 0.18.
                assert!(
                    (bed_pos.y - 0.33).abs() < 1e-5,
                    "PigBed pose at {bed_pos:?}"
                );
            }
        }
    }
}
