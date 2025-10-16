use core::task::Context;

use bracket_lib::prelude::*;


enum GameMode {
    Menu,
    Playing,
    End,
}// 游戏状态枚举，三种状态：菜单，游戏中，结束


//常用常量
const Screen_WIDTH : i32 = 80;//游戏屏幕宽度
const Screen_HEIGHT : i32 = 50;//游戏屏幕高度
const FRAME_DURATION : f32 = 75.0;//每帧持续时间


struct Player {//玩家结构体，包含位置和生命值
   x: i32,//水平位置，整数型
   y: i32,
    velocity: f32,//垂直速度，浮点型，为了下降得更，额流畅一些
}


impl Player {//为 player结构体实现一个相关联的构造函数
    fn new(x: i32, y: i32) -> Self {
        Player {
            x: 0,
            y: 0,
            velocity: 0.0,
        }
    }

    fn render(&self, ctx: &mut BTerm) {//渲染玩家
        ctx.set(0, self.y, YELLOW, BLACK, to_cp437('@'));//使用context set函数，在指定位置绘制玩家字符
    }

    fn gravity_and_move(&mut self) {//重力和移动函数
        if self.velocity < 2.0 {//如果速度小于2
            self.velocity += 0.2;//速度增加0.2
        }
        self.y += self.velocity as i32;//y位置增加速度值
        self.x += 1;//x位置每次增加1，向右移动

        if self.y < 0 {//如果y位置小于0，说明到达顶部
            self.y = 0;//将y位置设置为0，防止超出屏幕
        }
    }

    fn fly_up(&mut self) {//飞行函数
        self.velocity = -2.0;//按下空格键时，速度设为-2，向上移动,正常速度方向向下
    }

}

struct obstacle {//障碍物结构体，包含位置
    x: i32,//世界空间的横坐标
    gap_y: i32,//障碍物中间的缺口y位置,缺口大小是gap_y - (gap_size/2) 到 gap_y + (gap_size/2)
    size: i32,//缺口大小
}

impl obstacle {
    fn new(x: i32, score: i32) -> Self {
        let mut rng = RandomNumberGenerator::new();
        obstacle {
            x,
            gap_y: rng.range(10, 40),//随机生成缺口y位置
            size: i32::max(2, 20 - score),//缺口大小根据缺口y位置动态调整，防止过大或过小,最小2个单位
        }
    }

    fn render(&mut self, ctx: &mut BTerm, player_x: i32) {//渲染障碍物,player_x是玩家的x位置
        let screen_x : i32 = self.x - player_x;//将世界空间的x位置转换为屏幕空间的x位置
        let half_size: i32 = self.size / 2;//计算缺口的一半大小


        for y in 0..self.gap_y - half_size {//绘制缺口上方的部分
            ctx.set(screen_x, y, GREEN, BLACK, to_cp437('|'));//管道符号使用 |
        }
        for y in self.gap_y + half_size..Screen_HEIGHT {//绘制缺口下方的部分
            ctx.set(screen_x, y, GREEN, BLACK, to_cp437('|'));
        }
    }

    fn hit_obstacle(&self, player: &Player) -> bool {//检测玩家是否碰到障碍物
        let half_size = self.size / 2;//计算缺口的一半大小
        let player_y = player.y;//获取玩家的y位置

        if player.x == self.x {//如果玩家的x位置等于障碍物的x位置，说明在同一垂直线上
            if player_y < self.gap_y - half_size || player_y > self.gap_y + half_size {//如果玩家的y位置在缺口上方或下方
                return true;//返回true，表示碰撞
            }
        }
        false//否则返回false，表示未碰撞
    }
}

struct State {//游戏状态结构体，包含玩家，帧时间，游戏模式
    player: Player,//玩家
    frame_time: f32,//帧时间，表示这个游戏经过多少帧以后，累积了多少时间
    mode: GameMode,//模式
    obstacles: obstacle,
    score: i32,//分数
}

impl State {//实现一些方法：初始化游戏状态，开始游戏，重新开始，（显示）主菜单，（显示）死亡界面
    fn new() -> Self {
        State {
            player: Player::new(5, 25),//初始化玩家位置
            frame_time: 0.0,//初始帧时间为0
            mode: GameMode::Menu,//初始状态为菜单
            obstacles: obstacle::new(Screen_WIDTH, 0),//初始障碍物位置在屏幕右侧
            score: 0,//初始分数为0
        }
    }

    fn play(&mut self, ctx: &mut BTerm) {
        ctx.cls_bg(NAVY);//清屏并设置背景色为海军蓝 
        self.frame_time += ctx.frame_time_ms;//记录上次tick函数被调用，直到现在这个时间过了多少，每次tick调用的时候

        if self.frame_time > FRAME_DURATION {//如果累积帧时间大于每帧持续时间
            self.frame_time = 0.0;//重置帧时间
            self.player.gravity_and_move();//即可进行物理上的动作，调用玩家的重力和移动函数
        }
        
        //若放在上述if语句内部，则在if生效前，玩家按空格键都会无效
        if let Some(VirtualKeyCode::Space) = ctx.key {//如果检测到按下空格键
            self.player.fly_up();//调用玩家的飞行函数
        }

        self.player.render(ctx);//渲染玩家
        ctx.print(0, 0, "Press SPACE to fly up.");//在屏幕左上角打印提示信息
        ctx.print(0, 1, &format!("Score: {}", self.score));//打印分数

        self.obstacles.render(ctx, self.player.x);//渲染障碍物
        if self.player.x > self.obstacles.x {//如果玩家的x位置大于障碍物的x位置，说明玩家已经通过了障碍物
            self.score += 1;//分数加1
            self.obstacles = obstacle::new(self.player.x + Screen_WIDTH, self.score);//生成新的障碍物，位置在屏幕右侧
        }

        if self.player.y > Screen_HEIGHT || self.obstacles.hit_obstacle(&self.player) {//如果玩家的y位置超过屏幕高度，或者玩家碰到障碍物
            self.mode = GameMode::End;//游戏结束
        }

    }

    fn restart(&mut self, ctx: &mut BTerm) {
        self.player = Player::new(5, 25);//重新初始化玩家位置
        self.frame_time = 0.0;//重置帧时间
        self.mode = GameMode::Playing;//重开
        self.obstacles = obstacle::new(Screen_WIDTH, 0);//重新初始化障碍物位置
        self.score = 0;//重置分数
    }

    fn main_menu(&mut self, ctx: &mut BTerm) {
        ctx.cls();//清屏
        ctx.print_centered(5, "Welcome ");//在屏幕中央打印欢迎信息
        ctx.print_centered(8, "(P) Play Game");//打印开始游戏选项
        ctx.print_centered(9, "(Q) Quit Game");//打印退出游戏选项
        ctx.print_centered(12, "Developed by wxa");//打印开发者信息

        if let Some(key) = ctx.key {//根据用户输入进行相应操作
            match key {
                VirtualKeyCode::P => self.restart(ctx),//按P键开始游戏
                VirtualKeyCode::Q => ctx.quit(),//按Q键退出游戏
                _ => {}
            }
        }
    }

    fn dead(&mut self, ctx: &mut BTerm) {
        ctx.cls();//清屏
        ctx.print_centered(5, "Wasted QAQ ");//打印死亡信息
        ctx.print_centered(6, &format!("Total scores: {} ", self.score));//打印得分
        ctx.print_centered(8, "(P) restrat");//打印重新开始选项
        ctx.print_centered(9, "(Q) quit");//打印退出游戏选项

        if let Some(key) = ctx.key {
            match key {
                VirtualKeyCode::P => self.restart(ctx),
                VirtualKeyCode::Q => ctx.quitting = true,//按Q键退出游戏
                _ => {}
            }
        }
    }

}

impl GameState for State {//定义的State状态和这里的 T函数关联起来，就要实现GameState trait，即tick方法
    fn tick(&mut self, ctx: &mut BTerm) {//根据游戏当前状态，指示后续方向
        match self.mode {
            GameMode::Menu => self.main_menu(ctx),
            GameMode::Playing => self.play(ctx),
            GameMode::End => self.dead(ctx),
        }
    }
}

fn main() -> BError {//使用构建者模式，创建游戏窗口和terminal实例，然后执行
    let context= BTermBuilder::simple80x50()// 创建一个80x50的窗口
        .with_title("BirdFly")// 设置窗口标题
        .build()?;// 构建窗口
    
    main_loop(context, State::new())// 运行游戏主循环
}
