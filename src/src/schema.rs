// @generated automatically by Diesel CLI.

diesel::table! {
    concepts (id) {
        id -> Integer,
        handout_id -> Integer,
        name -> Text,
        description -> Text,
    }
}

diesel::table! {
    edges (prerequisite_id, concept_id) {
        prerequisite_id -> Integer,
        concept_id -> Integer,
    }
}

diesel::table! {
    events (id) {
        id -> Integer,
        lesson_id -> Integer,
        kind -> Text,
        term -> Nullable<Text>,
        question_id -> Nullable<Integer>,
        answer -> Nullable<Text>,
        passed -> Nullable<Integer>,
        created_at -> Text,
    }
}

diesel::table! {
    handouts (id) {
        id -> Integer,
        file_name -> Text,
        text -> Text,
        created_at -> Text,
    }
}

diesel::table! {
    lesson_concepts (lesson_id, concept_id) {
        lesson_id -> Integer,
        concept_id -> Integer,
    }
}

diesel::table! {
    lessons (id) {
        id -> Integer,
        handout_id -> Integer,
        position -> Integer,
        title -> Text,
        content -> Nullable<Text>,
    }
}

diesel::table! {
    mastery (concept_id) {
        concept_id -> Integer,
        state -> Text,
    }
}

diesel::table! {
    notes (lesson_id) {
        lesson_id -> Integer,
        content -> Text,
    }
}

diesel::table! {
    questions (id) {
        id -> Integer,
        lesson_id -> Integer,
        prompt -> Text,
        expected_answer -> Text,
    }
}

diesel::joinable!(concepts -> handouts (handout_id));
diesel::joinable!(events -> lessons (lesson_id));
diesel::joinable!(events -> questions (question_id));
diesel::joinable!(lesson_concepts -> concepts (concept_id));
diesel::joinable!(lesson_concepts -> lessons (lesson_id));
diesel::joinable!(lessons -> handouts (handout_id));
diesel::joinable!(mastery -> concepts (concept_id));
diesel::joinable!(notes -> lessons (lesson_id));
diesel::joinable!(questions -> lessons (lesson_id));

diesel::allow_tables_to_appear_in_same_query!(
    concepts,
    edges,
    events,
    handouts,
    lesson_concepts,
    lessons,
    mastery,
    notes,
    questions,
);
