//! C#: SqlDataProvider/Data/BufferInfo.cs (complete).
//! Owned by a game object, mutated during the fight: `Rc<T>` with `Cell`/`RefCell` fields.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/BufferInfo.cs:5
#[derive(Debug, Default)]
pub struct BufferInfo {
    /// C#: 25 BeginDate
    pub begin_date: Cell<NaiveDateTime>,
    /// C#: 38 Data
    pub data: RefCell<String>,
    /// C#: 51 IsExist
    pub is_exist: Cell<bool>,
    /// C#: 64 TemplateID
    pub template_id: Cell<i32>,
    /// C#: 77 Type
    pub type_: Cell<i32>,
    /// C#: 90 UserID
    pub user_id: Cell<i32>,
    /// C#: 103 ValidCount
    pub valid_count: Cell<i32>,
    /// C#: 116 ValidDate
    pub valid_date: Cell<i32>,
    /// C#: 129 Value
    pub value: Cell<i32>,
}

impl BufferInfo {
    /// C#: SqlDataProvider/Data/BufferInfo.cs:142
    pub fn get_end_date(&self) -> NaiveDateTime {
        self.begin_date.get() + chrono::Duration::minutes(self.valid_date.get() as i64)
    }
    /// C#: SqlDataProvider/Data/BufferInfo.cs:147
    pub fn is_valid(&self) -> bool {
        self.begin_date.get() + chrono::Duration::minutes(self.valid_date.get() as i64) > clock::now()
    }
}
