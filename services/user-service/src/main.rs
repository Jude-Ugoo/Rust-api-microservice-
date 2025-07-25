use actix_web::{App, HttpResponse, HttpServer, post, web};
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use diesel::result::DatabaseErrorKind;
use shared::ErrorResponse;

mod models;
mod schema;

use crate::models::{LoginRequest, LoginResponse, NewUser, PublicUser, User, UserResponse};
use schema::users;

use bcrypt::{DEFAULT_COST, hash, verify};

type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

#[post("/register")]
async fn register(user: web::Json<NewUser>, pool: web::Data<DbPool>) -> HttpResponse {
    let mut conn = pool.get().unwrap();

    let hashed_password = match hash(&user.password, DEFAULT_COST) {
        Ok(hash) => hash,
        Err(_) => {
            return HttpResponse::InternalServerError().json(ErrorResponse {
                message: "Failed to hash password".to_string(),
            });
        }
    };

    // let now = chrono::Utc::now().naive_utc();

    let new_user = NewUser {
        name: user.name.clone(),
        email: user.email.clone(),
        password: hashed_password,
        // created_at: now,
    };

    match diesel::insert_into(users::table)
        .values(&new_user)
        .get_result::<User>(&mut conn)
    {
        Ok(inserted_user) => HttpResponse::Ok().json(UserResponse {
            message: "User registered successfully".to_string(),
            user: inserted_user,
        }),
        Err(diesel::result::Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)) => {
            HttpResponse::Conflict().json(ErrorResponse {
                message: "Email already in use".to_string(),
            })
        }
        Err(e) => {
            eprintln!("Insert error: {:?}", e);
            HttpResponse::BadRequest().json(ErrorResponse {
                message: "Failed to register user".to_string(),
            })
        }
    }
}

#[post("/login")]
async fn login(login_user: web::Json<LoginRequest>, pool: web::Data<DbPool>) -> HttpResponse {
    use schema::users::dsl::*;

    let mut conn = pool.get().unwrap();

    // Query user by email
    let user_result = users
        .filter(email.eq(&login_user.email))
        .first::<User>(&mut conn);

    let user = match user_result {
        Ok(u) => u,
        Err(diesel::result::Error::NotFound) => {
            return HttpResponse::NotFound().json(ErrorResponse {
                message: "User not found".to_string(),
            });
        }
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    // Check password
    match verify(&login_user.password, &user.password) {
        Ok(true) => {
            let public_user: PublicUser = user.into();
            return HttpResponse::Ok().json(LoginResponse {
                message: "Login successful".to_string(),
                user: public_user,
            });
        }
        Ok(false) | Err(_) => {
            return HttpResponse::Unauthorized().json(ErrorResponse {
                message: "Invalid Credentials".to_string(),
            });
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let bind_address = "0.0.0.0:8080";
    println!("Server running at http://{}", bind_address);

    dotenv::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = r2d2::Pool::builder()
        // .max_size(10)
        .build(manager)
        .expect("Failed to create pool");

    HttpServer::new(move || {
        App::new()
            .service(register)
            .service(login)
            .app_data(web::Data::new(pool.clone()))
    })
    .bind(bind_address)?
    .run()
    .await
}
