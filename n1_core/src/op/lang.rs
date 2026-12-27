use n1_html::DirectHTML;

/// All language translations.
pub struct Lang {
    /// The language code, used in HTML root lang attribute.
    pub code: &'static str,

    /// Slug of administrator.
    pub common_administor: DirectHTML<'static>,
    /// Cancel an operation
    pub common_cancel: DirectHTML<'static>,
    /// Help text of download button.
    pub common_download: DirectHTML<'static>,
    /// Edit the page button text.
    pub common_edit: DirectHTML<'static>,
    /// Anchor to the main block.
    pub common_gotomain: DirectHTML<'static>,
    /// Home anchor text.
    pub common_home: DirectHTML<'static>,
    /// Last edit label text.
    pub common_lastedit: DirectHTML<'static>,
    /// Save anchor text.
    pub common_menu: DirectHTML<'static>,
    /// Create a new item button text.
    pub common_new: DirectHTML<'static>,
    /// Boolean false label.
    pub common_no: DirectHTML<'static>,
    /// None permission label.
    pub common_none: DirectHTML<'static>,
    /// Read permission label.
    pub common_read: DirectHTML<'static>,
    /// Refresh anchor text.
    pub common_refresh: DirectHTML<'static>,
    /// renam a item button text.
    pub common_rename: DirectHTML<'static>,
    /// Remove button text.
    pub common_remove: DirectHTML<'static>,
    /// Confirmation message before removing an item.
    pub common_remove_confirm: DirectHTML<'static>,
    /// Save button text.
    pub common_save: DirectHTML<'static>,
    /// Write permission label.
    pub common_write: DirectHTML<'static>,
    /// Boolean true label.
    pub common_yes: DirectHTML<'static>,

    /// Add the user to a group.
    pub auth_action_add_user: DirectHTML<'static>,
    /// Add the user to a group, and indicate naming rules.
    pub auth_action_add_user_label: DirectHTML<'static>,
    /// Add the user to a group.
    pub auth_action_add_to_group: DirectHTML<'static>,
    /// Exit to a group button text.
    pub auth_action_user_group_rm: DirectHTML<'static>,
    /// Exit user to a group label text.
    pub auth_action_user_group_rm_label: DirectHTML<'static>,
    /// Move to another organization button text.
    pub auth_action_move: DirectHTML<'static>,
    /// Move to another organization label text.
    pub auth_action_move_label: DirectHTML<'static>,
    /// Reinit password button text.
    pub auth_action_password_button: DirectHTML<'static>,
    /// Description of the reinit password action.
    pub auth_action_password_desc: DirectHTML<'static>,
    /// Reinit password long long text (display in title attribute).
    pub auth_action_password_long: DirectHTML<'static>,
    /// Reinit password button short text.
    pub auth_action_password_short: DirectHTML<'static>,
    /// Rename button text.
    pub auth_action_set_name: DirectHTML<'static>,
    /// Text to describe name rules.
    pub auth_action_set_name_label: DirectHTML<'static>,
    /// Title to manage administrators.
    pub auth_admin_administrators: DirectHTML<'static>,
    /// Indicate if the user is an administrator.
    pub auth_admin_isadmin: DirectHTML<'static>,
    /// Toggle administrator status button.
    pub auth_admin_toogle: DirectHTML<'static>,
    /// Title to manage groups.
    pub auth_admin_groups: DirectHTML<'static>,
    /// Title to manage organizations.
    pub auth_admin_organization: DirectHTML<'static>,
    /// Title to manage users.
    pub auth_admin_users: DirectHTML<'static>,
    /// Create a new group.
    pub auth_group_new: DirectHTML<'static>,
    /// Linked entity (group or organization) label.
    pub auth_linked_entity: DirectHTML<'static>,
    /// Create a new organization.
    pub auth_org_new: DirectHTML<'static>,
    /// Edit the notice button message.
    pub auth_org_notice: DirectHTML<'static>,
    /// Can access to bio.
    pub auth_rights_bio: DirectHTML<'static>,
    /// Can access to file system.
    pub auth_rights_fs: DirectHTML<'static>,
    /// The user is an administrator of one organization.
    pub auth_rights_orgadmin: DirectHTML<'static>,
    /// Can access to wiki.
    pub auth_rights_wiki: DirectHTML<'static>,

    /// Is global administrator label.
    pub auth_user_isadmin: DirectHTML<'static>,
    /// Name of the users.
    pub auth_user_name: DirectHTML<'static>,

    /// Bio console name.
    pub bio: DirectHTML<'static>,
    /// Edit bio page title text.
    pub bio_edit_page: DirectHTML<'static>,
    /// Instruction of the bio text format.
    pub bio_edit_format_info: &'static [DirectHTML<'static>],

    /// File system name.
    pub fs: DirectHTML<'static>,
    /// Title for directory.
    pub fs_directory: DirectHTML<'static>,
    /// Help text to move an entry.
    pub fs_move: DirectHTML<'static>,
    /// Create a new directory.
    pub fs_new_directory: DirectHTML<'static>,
    /// Help text to remove an entry.
    pub fs_remove: DirectHTML<'static>,
    /// Size of a regular file
    pub fs_size: DirectHTML<'static>,
    /// Label text to upload a file.
    pub fs_upload: DirectHTML<'static>,

    /// Home anchor.
    pub home: DirectHTML<'static>,
    /// Home console title.
    pub home_title: DirectHTML<'static>,
    /// Label edit the home title.
    pub home_edit_title: DirectHTML<'static>,
    /// Label edit the home dscription.
    pub home_edit_description: DirectHTML<'static>,
    /// Label edit the page content.
    pub home_page_content: DirectHTML<'static>,

    /// Message to display when response successful.
    pub js_ok: DirectHTML<'static>,
    /// Message to display when an error occurs.
    pub js_error: DirectHTML<'static>,
    /// Message to display while waiting for a response.
    pub js_waiting: DirectHTML<'static>,

    /// Title for login page.
    pub login_title: DirectHTML<'static>,
    /// Account name label text.
    pub login_username: DirectHTML<'static>,
    /// Account password label text.
    pub login_password: DirectHTML<'static>,
    /// Login send button text.
    pub login_send: &'static str,

    /// Title for logout page.
    pub logout_title: DirectHTML<'static>,
    /// Tell the user they have been logged out.
    pub logout_info: DirectHTML<'static>,

    /// Label text for the menu legend.
    pub menu_legend_anchor: DirectHTML<'static>,
    /// Label text for the menu settings link.
    pub menu_legend_action: DirectHTML<'static>,
    /// Label text for the menu pop-up.
    pub menu_legend_pop: DirectHTML<'static>,
    /// Description text for the menu pop-up.
    pub menu_legend_pop_desc: DirectHTML<'static>,

    /// Title for wiki.
    pub wiki: DirectHTML<'static>,
    /// Add a new page title text.
    pub wiki_new_article: DirectHTML<'static>,
    /// Edit the page title text.
    pub wiki_edit_article: DirectHTML<'static>,
    /// Add a new page button text.
    pub wiki_new_article_button: DirectHTML<'static>,
    /// Title for the new article page input field.
    pub wiki_edit_article_title: DirectHTML<'static>,
    /// Slug for the new article page input field.
    pub wiki_edit_article_slug: DirectHTML<'static>,
    /// Content for the new article page input field.
    pub wiki_edit_article_content: DirectHTML<'static>,
    /// Public anchor to the published article.
    pub wiki_public_anchor: DirectHTML<'static>,
    /// Public zone wiki label text.
    pub wiki_public_zone: DirectHTML<'static>,
}

impl Lang {
    pub fn bool(&self, b: bool) -> DirectHTML<'static> {
        if b { self.common_yes } else { self.common_no }
    }
}
