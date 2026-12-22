use serde_json::{Value, json};

const PREPARING_TOOLS: [&str; 8] = [
    "survey_pages",
    "view_pages",
    "save_page_text",
    "read_resource",
    "search_notes",
    "read_notes",
    "add_notes",
    "edit_note",
];

pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: Value,
    pub gives_pictures: bool,
}

fn tool(
    name: &'static str,
    description: &'static str,
    properties: &Value,
    required: &[&str],
) -> Tool {
    Tool {
        name,
        description,
        parameters: json!({
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false,
        }),
        gives_pictures: false,
    }
}

fn number(description: &str) -> Value {
    json!({ "type": "integer", "description": description })
}

fn text(description: &str) -> Value {
    json!({ "type": "string", "description": description })
}

fn list(items: &Value, description: &str) -> Value {
    json!({ "type": "array", "items": items, "minItems": 1, "description": description })
}

fn item(properties: &Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

pub fn for_preparing() -> Vec<Tool> {
    let finish = tool(
        "finish_pages",
        "Say that the pages you were given are done, after every one has text and its concepts have notes. Adds these pages to the resource's overview note.",
        &json!({
            "last_page": number("The last page you were given."),
            "summary": text("What these pages teach, in two to four sentences."),
            "topics": list(
                &item(
                    &json!({
                        "page": number("Page number, counting from 1."),
                        "topic": text("Its topic, in a few words."),
                    }),
                    &["page", "topic"],
                ),
                "One for each page that isn't blank.",
            ),
            "existing_note_ids": {
                "type": "array",
                "items": number("Note id"),
                "description": "Notes the subject already had for concepts these pages teach, even if you added nothing to them. Empty if there are none.",
            },
        }),
        &["last_page", "summary", "topics", "existing_note_ids"],
    );
    all()
        .into_iter()
        .filter(|tool| PREPARING_TOOLS.contains(&tool.name))
        .chain([finish])
        .collect()
}

pub fn all() -> Vec<Tool> {
    [about_library(), about_resources(), about_notes()]
        .into_iter()
        .flatten()
        .collect()
}

fn about_library() -> Vec<Tool> {
    let one_subject = number("Only look in this subject. Leave out for all of them.");
    vec![
        tool(
            "view_library",
            "See what the student has. Without subject_ids: every subject with its id and how many notes and resources it has. With subject_ids: each note (id, known or learning, links) and each resource (id, pages, how many pages are searchable) in those subjects. Start here to get ids.",
            &json!({ "subject_ids": list(&number("Subject id"), "Subjects to list in full.") }),
            &[],
        ),
        tool(
            "add_subject",
            "Create a subject. Only when the student asks for one, or asks for work that fits none of theirs. Returns its id.",
            &json!({ "name": text("Course name, such as Organic Chemistry.") }),
            &["name"],
        ),
        tool(
            "file_chat",
            "File this general chat into the existing subject it is about. Fails if the chat already has a place.",
            &json!({ "subject_id": number("The subject this chat is about.") }),
            &["subject_id"],
        ),
        tool(
            "search_chats",
            "Search the student's other chats by keywords, for example to see what was taught or asked before. Returns the best matching messages, shortened.",
            &json!({ "query": text("A few keywords."), "subject_id": one_subject }),
            &["query"],
        ),
        tool(
            "suggest_resource",
            "Suggest a public https page or file, up to 50 MB, for a subject's resources. The student sees its address under your reply and chooses whether to download it.",
            &json!({
                "subject_id": number("The subject it is for."),
                "name": text("What to call it."),
                "url": text("Its full address, starting with https://."),
            }),
            &["subject_id", "name", "url"],
        ),
    ]
}

fn about_resources() -> Vec<Tool> {
    let resource = number("Resource id, from view_library.");
    let page = number("Page number, counting from 1.");
    vec![
        tool(
            "search_resources",
            "Search the text of the student's resources by keywords. Returns the six best passages with their resource and page. The cheapest way to find something. It can't find handwritten or scanned pages until their text is saved with save_page_text.",
            &json!({
                "query": text("Keywords, not a question. Any of them can match."),
                "subject_id": number("Only search this subject. Leave out for all of them."),
            }),
            &["query"],
        ),
        tool(
            "outline_resource",
            "See how a resource is laid out: how each page's text begins, and which pages have no text yet and need view_pages. Lists up to 150 pages at a time. Use it to choose pages before reading.",
            &json!({
                "resource_id": resource,
                "first_page": number("Page to start from. 1 if left out."),
            }),
            &["resource_id"],
        ),
        tool(
            "read_resource",
            "Read the text of a page, or of a range of pages. Long answers come in parts: give part to get the next one.",
            &json!({
                "resource_id": resource,
                "page": page,
                "last_page": number("Last page of a range. Leave out to read one page."),
                "part": number("Which part to read. 1 if left out."),
            }),
            &["resource_id", "page"],
        ),
        Tool {
            gives_pictures: true,
            ..tool(
                "survey_pages",
                "Look at up to 36 pages of a PDF at once, as small numbered pictures, 12 to a sheet. Neat handwriting, headings and diagrams can usually be read; small or untidy writing can't. Start here for a scanned or handwritten resource: it costs a sixth of view_pages for each page. Save the pages you can read clearly with save_page_text, and use view_pages for the rest.",
                &json!({
                    "resource_id": resource,
                    "first_page": page,
                    "last_page": number("Last page to show. Leave out for as many as fit."),
                }),
                &["resource_id", "first_page"],
            )
        },
        Tool {
            gives_pictures: true,
            ..tool(
                "view_pages",
                "Look at up to 4 pages as full pictures. You can read handwriting, scans, diagrams, equations and tables this way. Works for PDFs and for image files, which have one page. Save what you read with save_page_text so that no page has to be looked at twice.",
                &json!({
                    "resource_id": resource,
                    "pages": {
                        "type": "array",
                        "items": page,
                        "minItems": 1,
                        "maxItems": 4,
                        "description": "The pages to look at.",
                    },
                }),
                &["resource_id", "pages"],
            )
        },
        tool(
            "save_page_text",
            "Save the text you read from pictures of pages, so that search_resources, outline_resource and read_resource work on them from now on. Save every page you view. Start each page with its topic or heading, then keep its definitions, formulas, steps and examples, and describe diagrams in a line. Write [unclear] for anything you can't read, never a guess.",
            &json!({
                "resource_id": resource,
                "pages": list(
                    &item(
                        &json!({ "page": page, "text": text("What the page says.") }),
                        &["page", "text"],
                    ),
                    "The pages you read.",
                ),
                "replace": {
                    "type": "boolean",
                    "description": "Set to true to replace text a page already has, when that text is wrong.",
                },
            }),
            &["resource_id", "pages"],
        ),
        tool(
            "label_resource",
            "Rename a resource, move it to another subject, or both. Use it to give scanned files clear names, when the student asks for that.",
            &json!({
                "resource_id": resource,
                "name": text("The new name. Keep the file ending, such as .pdf."),
                "subject_id": number("The subject to move it to."),
            }),
            &["resource_id"],
        ),
    ]
}

fn about_notes() -> Vec<Tool> {
    let note = number("Note id, from view_library.");
    let one_subject = number("Only look in this subject. Leave out for all of them.");
    vec![
        tool(
            "make_notes",
            "Have StudySlime make the notes of these resources in the background, or carry on where it stopped, unless the student paused it: it reads every page, saves its text, and adds linked notes for the concepts and an overview note. Each resource is done once. The student sees the notes appear after your reply. The best way to build a knowledge graph from whole resources.",
            &json!({ "resource_ids": list(&number("Resource id"), "The resources to make notes from.") }),
            &["resource_ids"],
        ),
        tool(
            "check_graph",
            "Check the knowledge graph, which is the notes and the [[links]] between them. Counts notes and links, and lists links that lead nowhere, notes with no links and empty notes. Use it after changing several notes, and fix what it finds.",
            &json!({ "subject_id": one_subject }),
            &[],
        ),
        tool(
            "search_notes",
            "Search the names and text of the student's notes by keywords. Returns the best matches with their ids, shortened. Use it before adding notes, so that you extend one instead of repeating it.",
            &json!({ "query": text("A few keywords."), "subject_id": one_subject }),
            &["query"],
        ),
        tool(
            "read_notes",
            "Read the full text of one or more notes.",
            &json!({ "note_ids": list(&note, "The notes to read.") }),
            &["note_ids"],
        ),
        tool(
            "add_notes",
            "Add one or more notes to a subject. Each becomes a point in the knowledge graph. Write one concept per note in Markdown, and link related notes in the text with [[Note name]], including ones added in the same call. Add about ten at a time. Notes that can't be added are listed with the reason, and the rest are kept.",
            &json!({
                "subject_id": number("The subject they belong to."),
                "notes": list(
                    &item(
                        &json!({
                            "name": text("The concept, such as Nyquist rate. No square brackets."),
                            "text": text("The note in Markdown, with [[links]]."),
                        }),
                        &["name", "text"],
                    ),
                    "The notes to add.",
                ),
            }),
            &["subject_id", "notes"],
        ),
        tool(
            "edit_note",
            "Replace old_text with new_text in a note. Leave old_text empty to add new_text at the end.",
            &json!({
                "note_id": note,
                "old_text": text("Copied exactly from read_notes, and long enough to match one place only."),
                "new_text": text("What to put there. Empty to remove old_text."),
            }),
            &["note_id", "old_text", "new_text"],
        ),
        tool(
            "link_notes",
            "Connect notes in the knowledge graph without rewriting them. Adds [[links]] to the end of each from note. Links that are already there are left alone. To remove a link, use edit_note.",
            &json!({
                "links": list(
                    &item(
                        &json!({
                            "from_note_id": note,
                            "to_note_ids": list(&note, "The prerequisites or related notes it links to."),
                        }),
                        &["from_note_id", "to_note_ids"],
                    ),
                    "The links to add.",
                ),
            }),
            &["links"],
        ),
        tool(
            "label_note",
            "Rename a note, move it to another subject, or both. Links to it in other notes are updated for you.",
            &json!({
                "note_id": note,
                "name": text("The new name. No square brackets."),
                "subject_id": number("The subject to move it to."),
            }),
            &["note_id"],
        ),
        tool(
            "set_mastery",
            "Mark notes as known, after the student has shown they understand them by answering questions well, or as learning, when they have forgotten or got them wrong.",
            &json!({
                "note_ids": list(&note, "The notes to mark."),
                "mastery": { "type": "string", "enum": ["known", "learning"] },
            }),
            &["note_ids", "mastery"],
        ),
    ]
}
