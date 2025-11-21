#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, contracterror, Env, Address, String, Symbol, symbol_short};

#[contracttype]
#[derive(Clone)]
pub struct BookReview {
    pub review_id: u64,
    pub book_title: String,
    pub author: String,
    pub reviewer: Address,
    pub rating: u32, // 1-5 stars
    pub review_text: String,
    pub timestamp: u64,
    pub verified: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct Book {
    pub book_id: String,
    pub title: String,
    pub author: String,
    pub total_reviews: u64,
    pub average_rating: u32, // stored as rating * 100 for precision
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ReviewError {
    Unauthorized = 1,
    ReviewNotFound = 2,
    BookNotFound = 3,
    InvalidRating = 4,
    AlreadyReviewed = 5,
}

const BOOK_KEY: Symbol = symbol_short!("book");
const REVIEW_KEY: Symbol = symbol_short!("review");

#[contract]
pub struct ChainBookReview;

#[contractimpl]
impl ChainBookReview {
    // Register a new book in the system
    pub fn register_book(
        env: Env,
        book_id: String,
        title: String,
        author: String,
    ) {
        if env.storage().instance().has(&(BOOK_KEY, book_id.clone())) {
            panic!("Book ID already exists");
        }

        let book = Book {
            book_id: book_id.clone(),
            title,
            author,
            total_reviews: 0,
            average_rating: 0,
        };

        env.storage().instance().set(&(BOOK_KEY, book_id), &book);
    }

    // Submit a review for a book
    pub fn submit_review(
        env: Env,
        review_id: u64,
        book_id: String,
        book_title: String,
        author: String,
        rating: u32,
        review_text: String,
    ) -> Result<(), ReviewError> {
        if rating < 1 || rating > 5 {
            return Err(ReviewError::InvalidRating);
        }
        
        if env.storage().instance().has(&(REVIEW_KEY, review_id)) {
            panic!("Review ID already exists");
        }

        let review = BookReview {
            review_id,
            book_title,
            author,
            reviewer: env.current_contract_address(),
            rating,
            review_text,
            timestamp: env.ledger().timestamp(),
            verified: false,
        };

        env.storage().instance().set(&(REVIEW_KEY, review_id), &review);

        // Update book statistics if book exists
        if env.storage().instance().has(&(BOOK_KEY, book_id.clone())) {
            let mut book: Book = env.storage().instance().get(&(BOOK_KEY, book_id.clone())).unwrap();
            
            let current_total = (book.average_rating as u64) * book.total_reviews;
            let new_total = current_total + (rating as u64 * 100);
            book.total_reviews += 1;
            book.average_rating = (new_total / book.total_reviews) as u32;
            
            env.storage().instance().set(&(BOOK_KEY, book_id), &book);
        }

        Ok(())
    }

    // Verify a review (by moderator or authority)
    pub fn verify_review(env: Env, review_id: u64) -> Result<(), ReviewError> {
        let mut review: BookReview = env.storage().instance()
            .get(&(REVIEW_KEY, review_id))
            .ok_or(ReviewError::ReviewNotFound)?;

        if review.verified {
            panic!("Review already verified");
        }

        review.verified = true;
        env.storage().instance().set(&(REVIEW_KEY, review_id), &review);

        Ok(())
    }

    // Get review details
    pub fn get_review(env: Env, review_id: u64) -> Result<BookReview, ReviewError> {
        env.storage().instance()
            .get(&(REVIEW_KEY, review_id))
            .ok_or(ReviewError::ReviewNotFound)
    }

    // Get book details and statistics
    pub fn get_book(env: Env, book_id: String) -> Result<Book, ReviewError> {
        env.storage().instance()
            .get(&(BOOK_KEY, book_id))
            .ok_or(ReviewError::BookNotFound)
    }
}
