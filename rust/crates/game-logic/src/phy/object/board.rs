//! C#: Game.Logic/Phy/Object/Board.cs (complete). PVE board (`Board : Physics`, not a PhysicalObj).

use crate::prelude::*;

/// C#: Phy/Object/Board.cs:5 `class Board : Physics`
pub struct Board {
    pub me: Weak<Board>,
    pub phys: PhysicsData,
    /// C#: 7 _type
    pub type_: Cell<i32>,
    /// C#: 9 _templateId
    pub template_id: Cell<i32>,
    /// C#: 11 _valueType
    pub value_type: Cell<i32>,
    /// C#: 13 _value
    pub value: Cell<i32>,
    /// C#: 15 _rotate
    pub rotate: Cell<i32>,
    /// C#: 17 _state
    pub state: Cell<i32>,
}

impl std::ops::Deref for Board {
    type Target = PhysicsData;
    fn deref(&self) -> &PhysicsData {
        &self.phys
    }
}

impl Board {
    /// C#: Phy/Object/Board.cs:91 `Board(id, type, templateId, valueType, value, rotate, state)`
    pub fn new(id: i32, type_: i32, template_id: i32, value_type: i32, value: i32, rotate: i32, state: i32) -> Rc<Board> {
        let phys = PhysicsData::new(id);
        phys.rect.set(Rectangle::new(-52, -9, 104, 20));
        Rc::new_cyclic(|me| Board {
            me: me.clone(),
            phys,
            type_: Cell::new(type_),
            template_id: Cell::new(template_id),
            value_type: Cell::new(value_type),
            value: Cell::new(value),
            rotate: Cell::new(rotate),
            state: Cell::new(state),
        })
    }
    /// C#: Phy/Object/Board.cs:103 `Board(id, templateId, valueType, value)` (_type, _rotate, _state stay 0)
    pub fn new_value(id: i32, template_id: i32, value_type: i32, value: i32) -> Rc<Board> {
        Board::new(id, 0, template_id, value_type, value, 0, 0)
    }
    pub fn me(&self) -> Rc<Board> {
        self.me.upgrade().expect("Board alive")
    }
    /// C#: Board.cs:19 property `Type`
    pub fn type_(&self) -> i32 { self.type_.get() }
    pub fn set_type_(&self, value: i32) { self.type_.set(value) }
    /// C#: Board.cs:31 property `TemplateId`
    pub fn template_id(&self) -> i32 { self.template_id.get() }
    pub fn set_template_id(&self, value: i32) { self.template_id.set(value) }
    /// C#: Board.cs:43 property `ValueType`
    pub fn value_type(&self) -> i32 { self.value_type.get() }
    pub fn set_value_type(&self, value: i32) { self.value_type.set(value) }
    /// C#: Board.cs:55 property `Value`
    pub fn value(&self) -> i32 { self.value.get() }
    pub fn set_value(&self, value: i32) { self.value.set(value) }
    /// C#: Board.cs:67 property `Rotate`
    pub fn rotate(&self) -> i32 { self.rotate.get() }
    pub fn set_rotate(&self, value: i32) { self.rotate.set(value) }
    /// C#: Board.cs:79 property `State`
    pub fn state(&self) -> i32 { self.state.get() }
    pub fn set_state(&self, value: i32) { self.state.set(value) }
}

impl PhysObj for Board {
    fn phys(&self) -> &PhysicsData {
        &self.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_board(&self) -> Option<Rc<Board>> {
        Some(self.me())
    }
    fn x(&self) -> i32 {
        physics::base_x(self)
    }
    fn y(&self) -> i32 {
        physics::base_y(self)
    }
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>) {
        physics::base_collided_by_object(self, phy)
    }
    fn die(&self) {
        physics::base_die(self)
    }
    fn dispose(&self) {
        physics::base_dispose(self)
    }
    fn get_collide_point(&self) -> Point {
        physics::base_get_collide_point(self)
    }
    fn prepare_new_turn(&self) {
        physics::base_prepare_new_turn(self)
    }
    fn set_map(&self, map: Option<&Rc<Map>>) {
        physics::base_set_map(self, map)
    }
    fn set_xy(&self, x: i32, y: i32) {
        physics::base_set_xy(self, x, y)
    }
    fn start_moving(&self) {
        physics::base_start_moving(self)
    }
    fn stop_moving(&self) {
        physics::base_stop_moving(self)
    }
}
