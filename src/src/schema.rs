// @generated automatically by Diesel CLI.

diesel::table! {
    agents (id) {
        id -> Text,
        key_ending -> Nullable<Text>,
    }
}

diesel::table! {
    exchanges (id) {
        id -> Integer,
        session_id -> Integer,
        question -> Text,
        agent_name -> Nullable<Text>,
        answer -> Nullable<Text>,
        error -> Nullable<Text>,
        note_id -> Nullable<Integer>,
        added_to_subject_id -> Nullable<Integer>,
        changes -> Text,
    }
}

diesel::table! {
    note_resources (note_id, resource_id) {
        note_id -> Integer,
        resource_id -> Integer,
    }
}

diesel::table! {
    notes (id) {
        id -> Integer,
        subject_id -> Integer,
        name -> Text,
        text -> Text,
        mastery -> Text,
    }
}

diesel::table! {
    page_counts (resource_id) {
        resource_id -> Integer,
        pages -> Integer,
    }
}

diesel::table! {
    pictures (resource_id, first_page, last_page) {
        resource_id -> Integer,
        first_page -> Integer,
        last_page -> Integer,
        image -> Nullable<Text>,
        problem -> Nullable<Text>,
    }
}

diesel::table! {
    preparations (resource_id) {
        resource_id -> Integer,
        state -> Text,
        pages_done -> Integer,
        overview_id -> Nullable<Integer>,
        problem -> Nullable<Text>,
        changes -> Text,
    }
}

diesel::table! {
    resources (id) {
        id -> Integer,
        subject_id -> Integer,
        name -> Text,
        media_type -> Text,
        added_by -> Text,
        reading -> Text,
        content -> Binary,
    }
}

diesel::table! {
    sessions (id) {
        id -> Integer,
        subject_id -> Nullable<Integer>,
        name -> Text,
        placed_by_student -> Integer,
    }
}

diesel::table! {
    subjects (id) {
        id -> Integer,
        name -> Text,
    }
}

diesel::table! {
    suggestions (id) {
        id -> Integer,
        exchange_id -> Integer,
        subject_id -> Integer,
        name -> Text,
        url -> Text,
    }
}

diesel::joinable!(exchanges -> notes (note_id));
diesel::joinable!(exchanges -> sessions (session_id));
diesel::joinable!(exchanges -> subjects (added_to_subject_id));
diesel::joinable!(note_resources -> notes (note_id));
diesel::joinable!(note_resources -> resources (resource_id));
diesel::joinable!(notes -> subjects (subject_id));
diesel::joinable!(page_counts -> resources (resource_id));
diesel::joinable!(pictures -> resources (resource_id));
diesel::joinable!(preparations -> notes (overview_id));
diesel::joinable!(preparations -> resources (resource_id));
diesel::joinable!(resources -> subjects (subject_id));
diesel::joinable!(sessions -> subjects (subject_id));
diesel::joinable!(suggestions -> exchanges (exchange_id));
diesel::joinable!(suggestions -> subjects (subject_id));

diesel::allow_tables_to_appear_in_same_query!(
    agents,
    exchanges,
    note_resources,
    notes,
    page_counts,
    pictures,
    preparations,
    resources,
    sessions,
    subjects,
    suggestions,
);
