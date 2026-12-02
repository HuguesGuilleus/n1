use n1_html::DirectHTML;

use super::Lang;

pub const LANG_FR: Lang = Lang {
    code: "fr",

    common_administor: DirectHTML("Administrateur"),
    common_cancel: DirectHTML("Annuler"),
    common_download: DirectHTML("Télécharger"),
    common_edit: DirectHTML("Modifier"),
    common_gotomain: DirectHTML("Aller au contenu"),
    common_home: DirectHTML("Accueil"),
    common_lastedit: DirectHTML("Dernière modification\u{202F}: "),
    common_menu: DirectHTML("Menu"),
    common_no: DirectHTML("NON"),
    common_remove_confirm: DirectHTML("Êtes-vous sûr de vouloir supprimer\u{00A0}?"),
    common_remove: DirectHTML("Supprimer"),
    common_save: DirectHTML("Enregistrer"),
    common_yes: DirectHTML("OUI"),

    auth_action_addgroup: DirectHTML("Ajouter à un groupe"),
    auth_action_exit: DirectHTML("Quitter"),
    auth_action_move: DirectHTML("Transférer"),
    auth_action_password_long: DirectHTML("Réinit le mot de passe"),
    auth_action_password_short: DirectHTML("mdp"),
    auth_action_rename: DirectHTML("Renommer"),
    auth_admin_groups: DirectHTML("Gérer les groupes"),
    auth_admin_users: DirectHTML("Gérer les utilisateurs"),
    auth_group_name: DirectHTML("Groupe"),
    auth_linked_entity: DirectHTML("Entité liée"),
    auth_rights_bio: DirectHTML("Bio"),
    auth_rights_fs: DirectHTML("Système de fichiers"),
    auth_rights_orgadmin: DirectHTML("Administrateur d'un organisation"),
    auth_rights_wiki: DirectHTML("Wiki"),
    auth_user_isadmin: DirectHTML("Administrateur"),
    auth_user_name: DirectHTML("Pseudo"),
    common_none: DirectHTML("Aucun"),
    common_read: DirectHTML("Lecture"),
    common_write: DirectHTML("Écriture"),

    bio: DirectHTML("Bio"),
    bio_edit_page: DirectHTML("Modifier la page de bio de @"),
    bio_edit_format_info: &[
        DirectHTML("Chaque ligne est analysée séparément\u{202F}:"),
        DirectHTML("- comme un lien (commençant par l'URL)\u{00A0};"),
        DirectHTML("- comme un lien de réseau social commençant par 'me+https://'\u{00A0};"),
        DirectHTML("- comme un simple paragraphe\u{00A0};"),
        DirectHTML("Si le contenu de la bio est vide, aucune page n'est générée."),
    ],

    fs: DirectHTML("Fichiers"),
    fs_directory: DirectHTML("Répertoire"),
    fs_move: DirectHTML("Déplacer"),
    fs_new_directory: DirectHTML("Créer un nouveau répertoire"),
    fs_remove: DirectHTML("Supprimer"),
    fs_upload: DirectHTML("Téléverser"),

    home: DirectHTML("Accueil"),
    home_title: DirectHTML("Home editor"),
    home_edit_title: DirectHTML("Titre\u{00A0}:"),
    home_edit_description: DirectHTML("Description\u{00A0}:"),
    home_page_content: DirectHTML(
        "Contenu de la page d'accueil, utilisez des lignes vides pour séparer les paragraphes\u{202F}:",
    ),

    js_ok: DirectHTML("OK"),
    js_error: DirectHTML("Erreur\u{00A0}: "),
    js_waiting: DirectHTML("En attente..."),

    login_title: DirectHTML("Connexion"),
    login_username: DirectHTML("Compte ou pseudo"),
    login_password: DirectHTML("Mot de passe"),
    login_send: "Se connecter",

    logout_title: DirectHTML("Déconnexion"),
    logout_info: DirectHTML("Vous avez été déconnecté."),

    wiki: DirectHTML("Wiki"),
    wiki_edit_article: DirectHTML("Modification d'un article"),
    wiki_new_article_button: DirectHTML("Ajouter un nouvel article"),
    wiki_edit_article_title: DirectHTML("Titre\u{00A0}:"),
    wiki_edit_article_slug: DirectHTML("Identifiant de l'URL\u{00A0}:"),
    wiki_edit_article_content: DirectHTML("Contenu\u{00A0}:"),
    wiki_new_article: DirectHTML("Nouvel article"),
    wiki_public_anchor: DirectHTML("Article public"),
    wiki_public_zone: DirectHTML("Partie publique"),
};
