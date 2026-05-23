#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    symbol_short, Env, String, Symbol, Vec,
};

#[contracttype]
#[derive(Clone)]
pub struct Question {
    id: u64,
    question: String,
    answer: u32,
}

const QUESTION_DATA: Symbol = symbol_short!("QUESTIONS");

#[contract]
pub struct QuestionGeneratorContract;

#[contractimpl]
impl QuestionGeneratorContract {

    pub fn get_questions(env: Env) -> Vec<Question> {
        env.storage()
            .instance()
            .get(&QUESTION_DATA)
            .unwrap_or(Vec::new(&env))
    }

    pub fn generate_question(env: Env) -> String {

        let mut questions: Vec<Question> = env.storage()
            .instance()
            .get(&QUESTION_DATA)
            .unwrap_or(Vec::new(&env));

        // Random angka manual
        let a: u32 = ((env.prng().gen::<u64>() % 100) + 1) as u32;
        let b: u32 = ((env.prng().gen::<u64>() % 100) + 1) as u32;

        let text = String::from_str(
            &env,
            "Berapa hasil penjumlahan?"
        );

        let question = Question {
            id: env.prng().gen::<u64>(),
            question: text,
            answer: a + b,
        };

        questions.push_back(question);

        env.storage()
            .instance()
            .set(&QUESTION_DATA, &questions);

        String::from_str(&env, "Soal berhasil dibuat")
    }

    pub fn delete_question(env: Env, id: u64) -> String {

        let mut questions: Vec<Question> = env.storage()
            .instance()
            .get(&QUESTION_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..questions.len() {

            if questions.get(i).unwrap().id == id {

                questions.remove(i);

                env.storage()
                    .instance()
                    .set(&QUESTION_DATA, &questions);

                return String::from_str(
                    &env,
                    "Soal berhasil dihapus"
                );
            }
        }

        String::from_str(&env, "Soal tidak ditemukan")
    }
}

mod test;