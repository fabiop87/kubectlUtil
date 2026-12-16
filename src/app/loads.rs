//! Carregamento em cadeia das listas: escolher o contexto traz os namespaces;
//! escolher o namespace traz Pods e Services. Só roda após uma ação do usuário
//! e não sobrescreve o painel de saída, a menos que dê erro.

use super::KubectlUtilApp;
use super::status::Status;
use crate::action::Action;
use crate::command::CommandResult;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Load {
    Namespaces,
    Pods,
    Services,
}

/// Seleção para a qual a lista em andamento foi pedida.
pub(super) struct Scope {
    context: String,
    namespace: String,
}

impl KubectlUtilApp {
    /// Substitui a fila pendente e começa assim que não houver operação em andamento.
    pub(super) fn queue_loads(&mut self, loads: &[Load]) {
        self.pending_loads = loads.iter().copied().collect();
        self.run_next_load();
    }

    pub(super) fn run_next_load(&mut self) {
        while !self.busy {
            let Some(load) = self.pending_loads.pop_front() else {
                return;
            };
            if load != Load::Namespaces && self.namespace.trimmed().is_empty() {
                continue;
            }
            self.auto_load = Some(Scope {
                context: self.context.value.clone(),
                namespace: self.namespace.value.clone(),
            });
            match load {
                Load::Namespaces => self.refresh_namespaces(),
                Load::Pods => self.load_pods(),
                Load::Services => self.load_services(),
            }
        }
    }

    /// Trata o fim de uma lista automática. Devolve `false` quando o resultado
    /// deve seguir o caminho normal (erro, que precisa aparecer no painel).
    pub(super) fn finish_auto_load(&mut self, scope: Scope, result: &CommandResult) -> bool {
        // A seleção mudou enquanto a consulta rodava: o resultado não vale mais.
        let stale = scope.context != self.context.value
            || (result.action != Action::Namespaces && scope.namespace != self.namespace.value);
        if stale {
            self.run_next_load();
            return true;
        }
        if !result.success {
            self.pending_loads.clear();
            return false;
        }
        self.apply_success(result);
        self.status = Status::success("Listas atualizadas.");
        self.run_next_load();
        true
    }

    pub(super) fn select_context(&mut self, value: String) {
        if self.context.value != value {
            self.context.value = value;
            self.on_context_changed();
            if !self.context.trimmed().is_empty() {
                self.queue_loads(&[Load::Namespaces]);
            }
        }
    }

    pub(super) fn select_namespace(&mut self, value: String) {
        if self.namespace.value != value {
            self.set_namespace(value);
            self.reload_namespace_lists();
        }
    }

    pub(super) fn reload_namespace_lists(&mut self) {
        self.queue_loads(&[Load::Pods, Load::Services]);
    }

    /// Aplica o favorito e carrega as listas. Namespaces por último: quem não
    /// tem permissão de listá-los ainda recebe Pods e Services.
    pub(super) fn choose_favorite(&mut self, name: String) {
        self.apply_favorite(name);
        if !self.namespace.trimmed().is_empty() {
            self.queue_loads(&[Load::Pods, Load::Services, Load::Namespaces]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_app() -> KubectlUtilApp {
        let mut app = KubectlUtilApp::new();
        app.mock_mode = true;
        app
    }

    fn drain(app: &mut KubectlUtilApp) {
        while app.busy {
            let result = app.rx.recv().unwrap();
            app.handle_result(result);
        }
    }

    #[test]
    fn choosing_context_and_namespace_loads_lists_without_touching_output() {
        let mut app = mock_app();
        let output = app.output.clone();

        app.select_context("mock-dev".into());
        drain(&mut app);
        assert!(!app.namespace.items.is_empty());

        app.select_namespace(app.namespace.items[0].clone());
        drain(&mut app);
        assert!(!app.pod.items.is_empty());
        assert!(!app.service.items.is_empty());
        assert_eq!(app.output, output);
    }

    #[test]
    fn result_for_previous_namespace_is_discarded() {
        let mut app = mock_app();
        app.select_namespace("antigo".into());
        app.set_namespace("novo".into());
        let result = app.rx.recv().unwrap();
        app.pending_loads.clear();
        app.handle_result(result);
        assert!(app.pod.items.is_empty());
    }
}
