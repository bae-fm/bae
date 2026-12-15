package fm.bae.app.oauth

import android.content.Context
import fm.bae.app.OAuthProviders

/**
 * The baeium (S3-only) edition ships no account providers: its bridge bindings
 * lack the OAuth functions, so there is no [OAuthSignIn] to construct and no
 * provider that needs a sign-in is offered.
 */
fun loadOAuthProviders(context: Context): OAuthProviders? = null
