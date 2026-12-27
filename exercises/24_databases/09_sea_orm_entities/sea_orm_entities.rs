// sea_orm_entities: Rows as objects with SeaORM
//
// SeaORM is an async ORM built on sqlx. Each table is a module with an entity.
// From the struct `Model`, which is one row, it derives a second struct:
//
//     customer::ActiveModel { name: Set("Ada".into()), ..Default::default() }
//         .insert(db).await?;                        // returns the Model
//     customer::Entity::find_by_id(1).one(db).await?;   // Option<Model>
//
// Every field of an ActiveModel is `Set(value)`, `Unchanged(value)` or
// `NotSet`, and `update` writes only the fields that are `Set`.
// `model.into_active_model()` gives a version where all are `Unchanged`.
//
// Between reading a row and writing it back, others may change it. Writing
// more than you changed undoes their work. For sums, let the database
// calculate: `Entity::update_many().col_expr(column, expression)`.
//
// YOUR TASK: write the four functions.
//
// Check it:  cargo run -- check sea_orm_entities
// Stuck?     cargo run -- hint sea_orm_entities

use sea_orm::{DatabaseConnection, DbErr};

pub mod customer {
    use sea_orm::entity::prelude::*;

    #[sea_orm::model]
    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "customers")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub name: String,
        pub points: i32,
        #[sea_orm(has_many)]
        pub orders: HasMany<super::order::Entity>,
    }

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod order {
    use sea_orm::entity::prelude::*;

    #[sea_orm::model]
    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "orders")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub customer_id: i32,
        pub cents: i32,
        #[sea_orm(belongs_to, from = "customer_id", to = "id")]
        pub customer: HasOne<super::customer::Entity>,
    }

    impl ActiveModelBehavior for ActiveModel {}
}

/// Stores a new customer with 0 points.
pub async fn register(db: &DatabaseConnection, name: &str) -> Result<customer::Model, DbErr> {
    let _ = db;
    todo!("insert {name}")
}

/// Writes a new name. `customer` was read some time ago, and only the name
/// may change in the database.
pub async fn rename(
    db: &DatabaseConnection,
    customer: customer::Model,
    name: &str,
) -> Result<customer::Model, DbErr> {
    let _ = db;
    todo!("rename {customer:?} to {name}")
}

/// Adds points in one statement. Returns false if the customer doesn't exist.
pub async fn add_points(db: &DatabaseConnection, customer_id: i32, points: i32) -> Result<bool, DbErr> {
    let _ = db;
    todo!("add {points} to customer {customer_id}")
}

/// Returns all customers by id, each with the total of their orders in cents.
pub async fn totals(db: &DatabaseConnection) -> Result<Vec<(String, i64)>, DbErr> {
    let _ = db;
    todo!("find customers with their related orders")
}
