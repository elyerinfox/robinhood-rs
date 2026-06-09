//! `profiles.py` — account / basic / investment / portfolio / security / user.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{
    AccountProfile, BasicProfile, InvestmentProfile, PortfolioProfile, SecurityProfile, UserProfile,
};
use crate::urls::{
    account_profile_url, basic_profile_url, investment_profile_url, portfolio_profile_url,
    security_profile_url, user_profile_url,
};

impl Client {
    /// Account profile (day-trading info and cash held by Robinhood).
    pub async fn load_account_profile(
        &self,
        account_number: Option<&str>,
    ) -> Result<AccountProfile> {
        require_login!(self);
        let url = account_profile_url(account_number);
        if account_number.is_some() {
            self.get_regular(&url, &[]).await
        } else {
            self.get_indexzero(&url, &[])
                .await?
                .ok_or_else(|| Error::not_found("no account profile returned"))
        }
    }

    /// Basic personal profile (phone, city, marital status, date of birth).
    pub async fn load_basic_profile(&self) -> Result<BasicProfile> {
        require_login!(self);
        self.get_regular(&basic_profile_url(), &[]).await
    }

    /// Investment questionnaire answers.
    pub async fn load_investment_profile(&self) -> Result<InvestmentProfile> {
        require_login!(self);
        self.get_regular(&investment_profile_url(), &[]).await
    }

    /// Portfolio profile (withdrawable amount, market value, excess margin).
    pub async fn load_portfolio_profile(
        &self,
        account_number: Option<&str>,
    ) -> Result<PortfolioProfile> {
        require_login!(self);
        let url = portfolio_profile_url(account_number);
        if account_number.is_some() {
            self.get_regular(&url, &[]).await
        } else {
            self.get_indexzero(&url, &[])
                .await?
                .ok_or_else(|| Error::not_found("no portfolio profile returned"))
        }
    }

    /// Security profile.
    pub async fn load_security_profile(&self) -> Result<SecurityProfile> {
        require_login!(self);
        self.get_regular(&security_profile_url(), &[]).await
    }

    /// User profile (username, email, links to the other profiles).
    pub async fn load_user_profile(&self) -> Result<UserProfile> {
        require_login!(self);
        self.get_regular(&user_profile_url(), &[]).await
    }
}
