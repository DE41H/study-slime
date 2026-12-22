use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{Mutex, PoisonError},
};

use diesel::{QueryResult, prelude::*};
use serde::Serialize;

use crate::{
    database::{self, Problem},
    library,
    providers::{Fit, Reply, Request, Router, Turn},
    schema::{exchanges, sessions},
    teaching,
    tools::{Job, Toolbox},
};

const EARLIER_TURNS: i64 = 30;
const QUICK_QUESTION_CHARACTERS: usize = 80;
const TERM_QUESTION: &str = "Explain this: ";

#[derive(Default)]
pub struct Answering(Mutex<HashSet<i32>>);

struct Claim<'a> {
    answering: &'a Answering,
    exchange_id: i32,
}

impl Answering {
    fn claim(&self, exchange_id: i32) -> Result<Claim<'_>, Problem> {
        let is_new = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(exchange_id);
        if is_new {
            Ok(Claim {
                answering: self,
                exchange_id,
            })
        } else {
            Err("This message is already being answered.".into())
        }
    }
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        self.answering
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.exchange_id);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    session_id: i32,
    exchange_id: i32,
}

struct Waiting {
    session_id: i32,
    question: String,
}

pub fn ask(
    connection: &mut SqliteConnection,
    session_id: Option<i32>,
    subject_id: Option<i32>,
    question: &str,
) -> Result<Asked, Problem> {
    let question = question.trim();
    if question.is_empty() {
        return Err("Write a message first.".into());
    }
    connection.immediate_transaction(|connection| {
        let session_id = if let Some(id) = session_id {
            session_subject(connection, id)?;
            id
        } else {
            if let Some(id) = subject_id {
                library::subject_name(connection, id)?;
            }
            diesel::insert_into(sessions::table)
                .values((
                    sessions::subject_id.eq(subject_id),
                    sessions::name.eq(question),
                ))
                .returning(sessions::id)
                .get_result(connection)?
        };
        let exchange_id = diesel::insert_into(exchanges::table)
            .values((
                exchanges::session_id.eq(session_id),
                exchanges::question.eq(question),
            ))
            .returning(exchanges::id)
            .get_result(connection)?;
        Ok(Asked {
            session_id,
            exchange_id,
        })
    })
}

fn session_subject(
    connection: &mut SqliteConnection,
    session_id: i32,
) -> Result<Option<i32>, Problem> {
    sessions::table
        .find(session_id)
        .select(sessions::subject_id)
        .first(connection)
        .optional()?
        .ok_or_else(|| "That chat doesn't exist. Start a new one.".into())
}

pub fn move_session(
    connection: &mut SqliteConnection,
    session_id: i32,
    subject_id: Option<i32>,
) -> Result<(), Problem> {
    session_subject(connection, session_id)?;
    if let Some(id) = subject_id {
        library::subject_name(connection, id)?;
    }
    diesel::update(sessions::table.find(session_id))
        .set((
            sessions::subject_id.eq(subject_id),
            sessions::placed_by_student.eq(1),
        ))
        .execute(connection)?;
    Ok(())
}

pub fn retry(connection: &mut SqliteConnection, exchange_id: i32) -> Result<(), Problem> {
    let retried = diesel::update(exchanges::table.find(exchange_id))
        .filter(exchanges::error.is_not_null())
        .set(exchanges::error.eq(None::<String>))
        .execute(connection)?;
    if retried == 0 {
        return Err("Only a message that failed can be tried again.".into());
    }
    Ok(())
}

pub fn fail_interrupted(connection: &mut SqliteConnection) -> QueryResult<()> {
    diesel::update(exchanges::table)
        .filter(exchanges::answer.is_null())
        .filter(exchanges::error.is_null())
        .set(exchanges::error.eq("StudySlime closed before this was answered."))
        .execute(connection)?;
    Ok(())
}

pub fn save_error(
    connection: &mut SqliteConnection,
    exchange_id: i32,
    error: &str,
) -> QueryResult<()> {
    diesel::update(exchanges::table.find(exchange_id))
        .filter(exchanges::answer.is_null())
        .filter(exchanges::error.is_null())
        .set(exchanges::error.eq(error))
        .execute(connection)?;
    Ok(())
}

fn save_reply(
    connection: &mut SqliteConnection,
    exchange_id: i32,
    reply: &Reply,
) -> QueryResult<()> {
    diesel::update(exchanges::table.find(exchange_id))
        .set((
            exchanges::answer.eq(&reply.answer),
            exchanges::agent_name.eq(&reply.agent_name),
            exchanges::error.eq(None::<String>),
        ))
        .execute(connection)?;
    Ok(())
}

pub fn ensure_waiting(connection: &mut SqliteConnection, exchange_id: i32) -> Result<(), Problem> {
    waiting(connection, exchange_id).map(drop)
}

fn waiting(connection: &mut SqliteConnection, exchange_id: i32) -> Result<Waiting, Problem> {
    exchanges::table
        .find(exchange_id)
        .filter(exchanges::answer.is_null())
        .filter(exchanges::error.is_null())
        .select((exchanges::session_id, exchanges::question))
        .first(connection)
        .optional()?
        .map(|(session_id, question)| Waiting {
            session_id,
            question,
        })
        .ok_or_else(|| "This message isn't waiting for an answer.".into())
}

fn earlier_turns(
    connection: &mut SqliteConnection,
    session_id: i32,
    exchange_id: i32,
) -> QueryResult<Vec<Turn>> {
    let mut turns = exchanges::table
        .filter(exchanges::session_id.eq(session_id))
        .filter(exchanges::id.lt(exchange_id))
        .filter(exchanges::answer.is_not_null())
        .select((exchanges::question, exchanges::answer.assume_not_null()))
        .order(exchanges::id.desc())
        .limit(EARLIER_TURNS)
        .load::<(String, String)>(connection)?
        .into_iter()
        .map(|(question, answer)| Turn { question, answer })
        .collect::<Vec<_>>();
    turns.reverse();
    Ok(turns)
}

pub fn record_change(
    connection: &mut SqliteConnection,
    exchange_id: i32,
    change: &str,
) -> QueryResult<()> {
    diesel::update(exchanges::table.find(exchange_id))
        .set(exchanges::changes.eq(exchanges::changes.concat(change)))
        .execute(connection)?;
    Ok(())
}

fn last_answer_saved_work(
    connection: &mut SqliteConnection,
    session_id: i32,
    exchange_id: i32,
) -> QueryResult<bool> {
    Ok(exchanges::table
        .filter(exchanges::session_id.eq(session_id))
        .filter(exchanges::id.lt(exchange_id))
        .order(exchanges::id.desc())
        .select(exchanges::changes.ne(""))
        .first(connection)
        .optional()?
        .unwrap_or_default())
}

fn reply(
    connection: &mut SqliteConnection,
    router: &Router,
    toolbox: &Toolbox,
    exchange_id: i32,
    message: Waiting,
) -> Result<Reply, Problem> {
    let agent_ids = library::agent_ids(connection)?;
    let earlier = earlier_turns(connection, message.session_id, exchange_id)?;
    let is_quick = !earlier.is_empty()
        && message.question.chars().count() < QUICK_QUESTION_CHARACTERS
        && (message.question.starts_with(TERM_QUESTION)
            || !last_answer_saved_work(connection, message.session_id, exchange_id)?);
    let request = Request {
        instructions: teaching::instructions(connection, message.session_id)?,
        earlier,
        question: message.question,
        fit: if is_quick { Fit::Quick } else { Fit::Teaching },
        needs_pictures: false,
    };
    Ok(router.reply(&agent_ids, &request, toolbox)?)
}

pub fn answer(
    database: PathBuf,
    answering: &Answering,
    router: &Router,
    exchange_id: i32,
) -> Result<(), Problem> {
    let _claim = answering.claim(exchange_id)?;
    let connection = &mut database::open(&database)?;
    let message = waiting(connection, exchange_id)?;
    let toolbox = Toolbox {
        database,
        job: Job::Chat(exchange_id),
    };
    let saved = match reply(connection, router, &toolbox, exchange_id, message) {
        Ok(reply) => save_reply(connection, exchange_id, &reply),
        Err(Problem(error)) => save_error(connection, exchange_id, &error),
    };
    if let Err(error) = saved {
        save_error(connection, exchange_id, &Problem::from(error).0)?;
    }
    Ok(())
}
