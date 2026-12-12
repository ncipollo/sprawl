//! The `debugging` topic: checking what a script returns from the terminal.

pub fn render() -> String {
    "DEBUGGING\n\
     sprawl debug <script> runs one section script without opening the\n\
     app and prints the section it returns.\n\n\
     \x20 sprawl debug ~/.sprawl/default/my_prs.js\n\n\
     <script> is a file path, so a script can be tested before it is\n\
     installed in ~/.sprawl/default. It runs the way it does in the\n\
     app, in the same sandbox with the same shell function. Nothing is\n\
     cached and nothing is written to ~/.sprawl/output.\n\n\
     OUTPUT\n\
     On success, stdout holds the section as pretty-printed JSON, the\n\
     same shape the server returns, with defaulted fields filled in.\n\
     The exit status is 0.\n\n\
     ERRORS\n\
     On failure, stdout stays empty, one line goes to stderr, and the\n\
     exit status is 1. The message says what went wrong:\n\
     \x20 could not be read    the file is missing or unreadable\n\
     \x20 failed               a syntax error, an uncaught throw, or a\n\
     \x20                      shell call that exited non-zero\n\
     \x20 did not end with     the final statement is not an object\n\
     \x20                      expression like ({ title, items });\n\
     \x20 unexpected shape     the object does not match the schema\n\n\
     See also (sprawl info <topic>): scripts, tiles,\n\
     groups, chart\n"
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_documents_the_command() {
        assert!(render().contains("sprawl debug <script>"));
    }

    #[test]
    fn page_documents_the_output_and_exit_statuses() {
        let page = render();

        assert!(page.contains("pretty-printed JSON"));
        assert!(page.contains("exit status is 1"));
    }

    #[test]
    fn page_documents_every_error_kind() {
        let page = render();

        assert!(page.contains("could not be read"));
        assert!(page.contains("failed"));
        assert!(page.contains("did not end with"));
        assert!(page.contains("unexpected shape"));
    }
}
