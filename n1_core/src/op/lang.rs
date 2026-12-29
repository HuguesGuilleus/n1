use n1_html::DirectHTML;

macro_rules! lang_item {
    ($( $name:ident = $english:literal / $help:literal , )*) => {
        /// All language translation
        pub struct Lang {
            $(
                #[doc = concat!($help, " // In english: `", $english,"`")]
                pub $name: DirectHTML<'static>,
            )*
        }

        pub const LANG_EN: Lang = Lang {
            $(
                $name: DirectHTML($english),
            )*
        };
    };
}

lang_item! {
    code = "en" / "The language code, used in HTML root lang attribute",

    common_administor = "Administrator" / "Slug of administrator",
    common_cancel = "Cancel" / "Cancel an operation",
    common_download = "Download" / "Help text of download button.",
    common_edit = "Edit" / "Edit the page button text.",
    common_gotomain = "Go to main" / "Anchor to the main block.",
    common_home = "Home" / "Home anchor text.",
    common_lastedit = "Last edit" / "Last edit label text.",
    common_menu = "Menu" / "Save anchor text.",
    common_new = "New" / "Create a new item button text.",
    common_no = "No" / "Boolean false label.",
    common_none = "None" / "None permission label.",
    common_read = "Read" / "Read permission label.",
    common_refresh = "Refresh" / "Refresh anchor text.",
    common_rename = "Rename" / "renam a item button text.",
    common_remove = "Remove" / "Remove button text.",
    common_remove_confirm = "Are you sure you want to remove this item?" / "Confirmation message before removing an item.",
    common_save = "Save" / "Save button text.",
    common_write = "Write" / "Write permission label.",
    common_yes = "Yes" / "Boolean true label.",

    auth_action_add_user = "Add user" / "Add the user to a group.",
    auth_action_add_user_label = "Add user" / "Add the user to a group, and indicate naming rules.",
    auth_action_add_to_group = "Add to group" / "Add the user to a group.",
    auth_action_user_group_rm = "Remove from group" / "Exit to a group button text.",
    auth_action_user_group_rm_label = "Remove user from group" / "Exit user to a group label text.",
    auth_action_move = "Move" / "Move to another organization button text.",
    auth_action_move_label = "Move to organization" / "Move to another organization label text.",
    auth_action_password_button = "Reset password" / "Reinit password button text.",
    auth_action_password_desc = "Reset the user's password." / "Description of the reinit password action.",
    auth_action_password_long = "Reset user password" / "Reinit password long long text (display in title attribute).",
    auth_action_password_short = "Reset password" / "Reinit password button short text.",
    auth_action_set_name = "Rename" / "Rename button text.",
    auth_action_set_name_label = "New name" / "Text to describe name rules.",
    auth_admin_administrators = "Administrators" / "Title to manage administrators.",
    auth_admin_isadmin = "Is administrator" / "Indicate if the user is an administrator.",
    auth_admin_toogle = "Toggle administrator" / "Toggle administrator status button.",
    auth_admin_groups = "Groups" / "Title to manage groups.",
    auth_admin_organization = "Organizations" / "Title to manage organizations.",
    auth_admin_users = "Users" / "Title to manage users.",
    auth_group_new = "New group" / "Create a new group.",
    auth_linked_entity = "Linked entity" / "Linked entity (group or organization) label.",
    auth_org_new = "New organization" / "Create a new organization.",
    auth_org_notice = "Edit notice" / "Edit the notice button message.",
    auth_rights_bio = "Bio" / "Can access to bio.",
    auth_rights_fs = "File system" / "Can access to file system.",
    auth_rights_orgadmin = "Organization administrator" / "The user is an administrator of one organization.",
    auth_rights_wiki = "Wiki" / "Can access to wiki.",

    auth_user_isadmin = "Global administrator" / "Is global administrator label.",
    auth_user_name = "Username" / "Name of the users.",

    bio = "Bio" / "Bio console name.",
    bio_edit_page = "Edit bio" / "Edit bio page title text.",
    bio_edit_format_info = "Each line is analyzed separately: - as a link (starting with the URL); - as a social network link starting with 'me+https://'; - as a simple paragraph; If the bio content is empty, no page are generated." / "Instruction of the bio text format.",

    fs = "File system" / "File system name.",
    fs_directory = "Directory" / "Title for directory.",
    fs_move = "Move" / "Help text to move an entry.",
    fs_new_directory = "New directory" / "Create a new directory.",
    fs_remove = "Remove" / "Help text to remove an entry.",
    fs_size = "Size" / "Size of a regular file",
    fs_upload = "Upload" / "Label text to upload a file.",

    home = "Home" / "Home anchor.",
    home_title = "Home" / "Home console title.",
    home_edit_title = "Title" / "Label edit the home title.",
    home_edit_description = "Description" / "Label edit the home dscription.",
    home_page_content = "Content" / "Label edit the page content.",

    js_ok = "OK" / "Message to display when response successful.",
    js_error = "Error" / "Message to display when an error occurs.",
    js_waiting = "Waiting..." / "Message to display while waiting for a response.",

    login_title = "Login" / "Title for login page.",
    login_username = "Username" / "Account name label text.",
    login_password = "Password" / "Account password label text.",
    login_send = "Login" / "Login send button text.",

    logout_title = "Logout" / "Title for logout page.",
    logout_info = "You have been logged out." / "Tell the user they have been logged out.",

    menu_legend_anchor = "Anchor" / "Label text for the menu legend.",
    menu_legend_action = "Settings" / "Label text for the menu settings link.",
    menu_legend_pop = "Menu" / "Label text for the menu pop-up.",
    menu_legend_pop_desc = "Open menu" / "Description text for the menu pop-up.",

    wiki = "Wiki" / "Title for wiki.",
    wiki_new_article = "New article" / "Add a new page title text.",
    wiki_edit_article = "Edit article" / "Edit the page title text.",
    wiki_new_article_button = "New article" / "Add a new page button text.",
    wiki_edit_article_title = "Title" / "Title for the new article page input field.",
    wiki_edit_article_slug = "Slug" / "Slug for the new article page input field.",
    wiki_edit_article_content = "Content" / "Content for the new article page input field.",
    wiki_public_anchor = "Public link" / "Public anchor to the published article.",
    wiki_public_zone = "Public zone" / "Public zone wiki label text.",
}

impl Lang {
    pub fn bool(&self, b: bool) -> DirectHTML<'static> {
        if b { self.common_yes } else { self.common_no }
    }
}
