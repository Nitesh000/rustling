// sea_orm_entities: Rows as objects with SeaORM (one possible solution)

use sea_orm::entity::prelude::*;
use sea_orm::{ExprTrait, IntoActiveModel, QueryOrder, Set};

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
    // `id` stays NotSet, so the database chooses it.
    customer::ActiveModel { name: Set(name.to_string()), points: Set(0), ..Default::default() }.insert(db).await
}

/// Writes a new name. `customer` was read some time ago, and only the name
/// may change in the database.
pub async fn rename(
    db: &DatabaseConnection,
    customer: customer::Model,
    name: &str,
) -> Result<customer::Model, DbErr> {
    // `reset_all()` or `points: Set(customer.points)` would write old points.
    let mut active = customer.into_active_model();
    active.name = Set(name.to_string());
    active.update(db).await
}

/// Adds points in one statement. Returns false if the customer doesn't exist.
pub async fn add_points(db: &DatabaseConnection, customer_id: i32, points: i32) -> Result<bool, DbErr> {
    let done = customer::Entity::update_many()
        .col_expr(customer::Column::Points, Expr::col(customer::Column::Points).add(points))
        .filter(customer::Column::Id.eq(customer_id))
        .exec(db)
        .await?;
    Ok(done.rows_affected == 1)
}

/// Returns all customers by id, each with the total of their orders in cents.
pub async fn totals(db: &DatabaseConnection) -> Result<Vec<(String, i64)>, DbErr> {
    // One query with a LEFT JOIN, so there is no N+1 problem, and customers
    // without orders are kept.
    let rows = customer::Entity::find()
        .find_with_related(order::Entity)
        .order_by_asc(customer::Column::Id)
        .all(db)
        .await?;
    // Many i32 values can add up to more than an i32 holds.
    Ok(rows.into_iter().map(|(c, orders)| (c.name, orders.iter().map(|o| i64::from(o.cents)).sum())).collect())
}
