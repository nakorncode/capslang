/// What an unelevated CapsLang should do next during Handoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandoffAction {
    ExitQuietly,
    RunTaskThenVerify,
    RequestUac,
    ShowUacCancelled,
}

/// First look: is CapsLang already up, and is the elevated task registered?
pub fn on_unelevated_start(instance_alive: bool, task_exists: bool) -> HandoffAction {
    if instance_alive {
        HandoffAction::ExitQuietly
    } else if task_exists {
        HandoffAction::RunTaskThenVerify
    } else {
        HandoffAction::RequestUac
    }
}

/// After `schtasks /Run` and a short wait: is the elevated instance actually up?
pub fn after_task_verify(instance_alive: bool) -> HandoffAction {
    if instance_alive {
        HandoffAction::ExitQuietly
    } else {
        HandoffAction::RequestUac
    }
}

/// After the UAC prompt.
pub fn after_uac(accepted: bool) -> HandoffAction {
    if accepted {
        HandoffAction::ExitQuietly
    } else {
        HandoffAction::ShowUacCancelled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn already_running_exits_quietly() {
        assert_eq!(
            on_unelevated_start(true, true),
            HandoffAction::ExitQuietly
        );
    }

    #[test]
    fn registered_task_is_tried_before_uac() {
        assert_eq!(
            on_unelevated_start(false, true),
            HandoffAction::RunTaskThenVerify
        );
    }

    #[test]
    fn missing_task_requests_uac() {
        assert_eq!(
            on_unelevated_start(false, false),
            HandoffAction::RequestUac
        );
    }

    #[test]
    fn task_success_is_not_enough_until_instance_is_alive() {
        assert_eq!(after_task_verify(false), HandoffAction::RequestUac);
        assert_eq!(after_task_verify(true), HandoffAction::ExitQuietly);
    }

    #[test]
    fn declined_uac_explains_why() {
        assert_eq!(after_uac(false), HandoffAction::ShowUacCancelled);
        assert_eq!(after_uac(true), HandoffAction::ExitQuietly);
    }
}
