//! Each person's own arrangement of the menus, which replaces the
//! household's `[menu]` lists for them.
//!
//! Here rather than in the config: the config is the house's, and a
//! person's menu holds their own artifacts, which nobody else's does.

use serde::{Deserialize, Serialize};
use sqlx::{Row, postgres::PgPool};

const SCHEMA: &str = "
create table if not exists person_menus (
    person     text primary key,
    avatar     text[] not null,
    main       text[] not null,
    hidden     text[] not null,
    updated_at timestamptz not null default now()
);
";

/// Both menus as one person arranged them: the entries after My
/// profile and after Home, in order, and what they put away.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonMenu {
    pub avatar: Vec<String>,
    pub main: Vec<String>,
    pub hidden: Vec<String>,
}

pub struct PostgresPersonMenus {
    pool: PgPool,
    describe: String,
    schema: tokio::sync::OnceCell<()>,
}

impl PostgresPersonMenus {
    pub fn new(pool: PgPool, describe: String) -> Self {
        Self {
            pool,
            describe,
            schema: tokio::sync::OnceCell::new(),
        }
    }

    async fn ensure_schema(&self) -> Result<(), String> {
        self.schema
            .get_or_try_init(|| async {
                sqlx::raw_sql(SCHEMA)
                    .execute(&self.pool)
                    .await
                    .map(|_| ())
                    .map_err(|e| format!("menus ({}): {e}", self.describe))
            })
            .await
            .copied()
    }

    /// `person`'s menu, or `None` while they follow the household's.
    pub async fn get(&self, person: &str) -> Result<Option<PersonMenu>, String> {
        self.ensure_schema().await?;
        let row = sqlx::query("select avatar, main, hidden from person_menus where person = $1")
            .bind(person)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| format!("reading a menu: {e}"))?;
        row.map(|r| {
            Ok(PersonMenu {
                avatar: r.try_get("avatar").map_err(|e| e.to_string())?,
                main: r.try_get("main").map_err(|e| e.to_string())?,
                hidden: r.try_get("hidden").map_err(|e| e.to_string())?,
            })
        })
        .transpose()
    }

    /// Keep `menu` as `person`'s, replacing any they had.
    pub async fn set(&self, person: &str, menu: &PersonMenu) -> Result<(), String> {
        self.ensure_schema().await?;
        sqlx::query(
            "insert into person_menus (person, avatar, main, hidden) values ($1, $2, $3, $4)
             on conflict (person) do update set
                 avatar = excluded.avatar, main = excluded.main,
                 hidden = excluded.hidden, updated_at = now()",
        )
        .bind(person)
        .bind(&menu.avatar)
        .bind(&menu.main)
        .bind(&menu.hidden)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("keeping a menu: {e}"))?;
        Ok(())
    }

    /// Back to the household's menu. Whether there was one to forget.
    pub async fn forget(&self, person: &str) -> Result<bool, String> {
        self.ensure_schema().await?;
        let done = sqlx::query("delete from person_menus where person = $1")
            .bind(person)
            .execute(&self.pool)
            .await
            .map_err(|e| format!("forgetting a menu: {e}"))?;
        Ok(done.rows_affected() > 0)
    }
}
