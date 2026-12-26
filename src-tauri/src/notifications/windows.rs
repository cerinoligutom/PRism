//! Windows notifications with a link of their own, so a click also works from
//! the notification centre and starts PRism after it was quit.

use prism_core::outlet::Notice;
use tauri::{AppHandle, Runtime};
use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows::core::HSTRING;

use super::Notifier;
use crate::links;

const TOAST_XML: &str = r#"<toast activationType="protocol"><visual><binding template="ToastGeneric"><text/><text/></binding></visual></toast>"#;

// Windows only shows notifications of apps it knows from the Start menu, and a
// development build isn't there.
const POWERSHELL_ID: &str =
    r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe";

pub struct Notifications<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> Notifications<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }
}

impl<R: Runtime> Notifier for Notifications<R> {
    fn show(&self, notice: &Notice) {
        let app = self.app.clone();
        let notice = notice.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(err) = show_blocking(&app, &notice) {
                tracing::warn!(%err, "couldn't show a notification");
            }
        });
    }
}

fn show_blocking<R: Runtime>(app: &AppHandle<R>, notice: &Notice) -> windows::core::Result<()> {
    let link = links::open_link(notice.opens.as_ref());
    let document = toast_document(notice, &link)?;
    let toast = ToastNotification::CreateToastNotification(&document)?;
    let application_id = HSTRING::from(application_id(app));
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&application_id)?;
    notifier.Show(&toast)
}

fn application_id<R: Runtime>(app: &AppHandle<R>) -> &str {
    if tauri::is_dev() {
        POWERSHELL_ID
    } else {
        app.config().identifier.as_str()
    }
}

fn toast_document(notice: &Notice, link: &str) -> windows::core::Result<XmlDocument> {
    let document = XmlDocument::new()?;
    document.LoadXml(&HSTRING::from(TOAST_XML))?;
    let root = document.DocumentElement()?;
    root.SetAttribute(&HSTRING::from("launch"), &HSTRING::from(link))?;
    let texts = root.SelectNodes(&HSTRING::from("//text"))?;
    texts
        .GetAt(0)?
        .SetInnerText(&HSTRING::from(notice.title.as_str()))?;
    texts
        .GetAt(1)?
        .SetInnerText(&HSTRING::from(notice.body.as_str()))?;
    Ok(document)
}

#[cfg(test)]
mod tests {
    use prism_core::model::{OpenPullRequest, PullRequestKey};

    use super::*;

    #[test]
    fn a_notification_document_has_its_title_body_and_link() {
        let notice = Notice {
            title: r#"Fix <b> & "quotes""#.into(),
            body: "ada replied in auth.rs:42 & more".into(),
            opens: Some(OpenPullRequest {
                pull_request: PullRequestKey {
                    account_id: 1,
                    id: "PR_kwDOA".into(),
                },
                ask: Some("stream:PRR_kwDOA=".into()),
            }),
        };
        let link = links::open_link(notice.opens.as_ref());
        let document = toast_document(&notice, &link).unwrap();

        let root = document.DocumentElement().unwrap();
        assert_eq!(root.GetAttribute(&HSTRING::from("launch")).unwrap(), link);
        let texts = root.SelectNodes(&HSTRING::from("//text")).unwrap();
        assert_eq!(texts.GetAt(0).unwrap().InnerText().unwrap(), notice.title);
        assert_eq!(texts.GetAt(1).unwrap().InnerText().unwrap(), notice.body);
    }
}
