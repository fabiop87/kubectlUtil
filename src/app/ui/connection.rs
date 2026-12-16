use super::*;
use crate::app::presets;

impl AppView {
    pub(super) fn connection(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let selectors = card(
            "Conexão Kubernetes",
            "Cada consulta usa o contexto e o namespace selecionados. As listas seguintes são carregadas a cada escolha.",
        )
        .child(
            form_row()
                .child(self.choice(
                    "context",
                    "Contexto",
                    |m| &m.context,
                    KubectlUtilApp::select_context,
                    window,
                    cx,
                ))
                .child(self.button("contexts", "Atualizar contextos", cx, |m| {
                    m.refresh_contexts()
                }))
                .child(
                    self.button("current-context", "Identificar contexto ativo", cx, |m| {
                        m.fetch_current_context()
                    }),
                )
                .child(
                    self.button("use-context", "Definir como padrão", cx, |m| {
                        m.use_selected_context()
                    })
                    .tooltip("Grava no kubeconfig e altera o contexto padrão dos seus outros terminais."),
                ),
        )
        .child(
            form_row()
                .child(self.choice(
                    "namespace",
                    "Namespace",
                    |m| &m.namespace,
                    KubectlUtilApp::select_namespace,
                    window,
                    cx,
                ))
                .child(self.field(
                    "namespace-manual",
                    "Ou digite o namespace (Enter)",
                    |m| &m.namespace.value,
                    KubectlUtilApp::set_namespace,
                    window,
                    cx,
                ))
                .child(self.button("namespaces", "Carregar namespaces", cx, |m| {
                    m.refresh_namespaces()
                })),
        )
        .child(
            form_row()
                .child(self.choice("pod", "Pod", |m| &m.pod, |m, v| m.pod.value = v, window, cx))
                .child(self.button("pods", "Carregar Pods", cx, |m| m.load_pods())),
        )
        .child(
            form_row()
                .child(self.choice(
                    "service",
                    "Service",
                    |m| &m.service,
                    |m, v| m.service.value = v,
                    window,
                    cx,
                ))
                .child(self.button("services", "Carregar Services", cx, |m| m.load_services())),
        );
        let favorites = card(
            "Favoritos",
            "Selecione um favorito para aplicar. Para adicionar ou editar, ajuste o nome e os campos da conexão acima.",
        )
        .children(self.model.favorites.error().map(|error| note(error.to_owned())))
        .child(
            form_row()
                .child(self.choice(
                    "favorite",
                    "Favorito",
                    |m| &m.favorites.selected,
                    KubectlUtilApp::choose_favorite,
                    window,
                    cx,
                ))
                .child(self.field(
                    "favorite-name",
                    "Nome do favorito",
                    |m| &m.favorites.name,
                    |m, name| m.favorites.name = name,
                    window,
                    cx,
                )),
        )
        .child(
            row()
                .child(self.button("favorite-add", "Adicionar", cx, |m| m.save_favorite(false)))
                .child(self.button("favorite-edit", "Salvar edição", cx, |m| m.save_favorite(true)))
                .child(
                    self.button("favorite-delete", "Excluir", cx, KubectlUtilApp::delete_favorite)
                        .danger(),
                ),
        );
        let mut forward = card(
            "Port Forward",
            "Cada encaminhamento usa uma porta local exclusiva.",
        )
        .child(
            form_row()
                .child(self.field(
                    "local-port",
                    "Porta local",
                    |m| &m.local_port,
                    |m, v| m.local_port = v,
                    window,
                    cx,
                ))
                .child(self.field(
                    "remote-port",
                    "Porta remota",
                    |m| &m.remote_port,
                    |m, v| m.remote_port = v,
                    window,
                    cx,
                )),
        )
        .child(
            row()
                .child(
                    self.button("forward-pod", "Encaminhar Pod", cx, |m| {
                        let pod = m.pod.trimmed().to_string();
                        if pod.is_empty() {
                            m.status = Status::warning("Selecione um Pod.");
                        } else {
                            m.start_port_forward(pod);
                        }
                    })
                    .primary(),
                )
                .child(
                    self.button("forward-service", "Encaminhar Service", cx, |m| {
                        let service = m.service.trimmed().to_string();
                        if service.is_empty() {
                            m.status = Status::warning("Selecione um Service.");
                        } else {
                            m.start_port_forward(format!("svc/{service}"));
                        }
                    }),
                ),
        );
        for (index, pf) in self.model.port_forwards.iter().enumerate() {
            forward =
                forward.child(
                    row()
                        .justify_between()
                        .px_3()
                        .py_2()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(rgb(LINE))
                        .bg(rgb(WELL))
                        .child(
                            row()
                                .gap_3()
                                .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(rgb(ACCENT)))
                                .child(div().font_family(MONO).child(format!(
                                    "localhost:{} → {}",
                                    pf.local_port, pf.remote_port
                                )))
                                .child(note(pf.target.to_string()))
                                .child(note(pf.namespace.to_string()))
                                .children(pf.backend.is_simulated().then(|| {
                                    div().text_xs().text_color(rgb(WARN)).child("simulado")
                                })),
                        )
                        .child(
                            Button::new(("stop-forward", index))
                                .label("Parar")
                                .small()
                                .danger()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.model.stop_port_forward(index);
                                    cx.notify();
                                })),
                        ),
                );
        }
        if !self.model.port_forwards.is_empty() {
            forward = forward.child(
                Button::new("stop-all")
                    .label("Parar todos")
                    .danger()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.stop_all_port_forwards();
                        cx.notify();
                    })),
            );
        }
        let needle = self.model.filter.to_lowercase();
        let service_view = card(
            "Visão por serviço",
            "Consulta somente leitura, sob demanda, com o contexto, o namespace e o Service selecionados.",
        )
        .child(
            row()
                .child(
                    self.button("service-overview", "Consultar serviço e diagnóstico", cx, |m| {
                        m.load_service_overview()
                    })
                    .primary(),
                )
                .child(self.button(
                    "service-parameters",
                    "Abrir caminho no Parameter Store",
                    cx,
                    |m| m.open_service_parameters(),
                )),
        )
        .child(note("Mapeamento opcional em service-paths.json: contexto/namespace/service → /caminho. Confira perfil e região na aba AWS. Nenhum valor é consultado automaticamente."));
        let explorer = card(
            "Explorador e diagnóstico",
            "A última listagem alimenta o filtro e o diagnóstico local.",
        )
        .child(
            row()
                .child(self.button("explorer", "Carregar Pods", cx, |m| m.load_pod_explorer()))
                .child(self.button("diagnose", "Diagnóstico rápido", cx, |m| {
                    m.run_pod_diagnostics()
                })),
        )
        .child(self.field(
            "pod-filter",
            "Filtrar lista carregada",
            |m| &m.filter,
            |m, v| m.filter = v,
            window,
            cx,
        ))
        .child(
            theme::well()
                .id("explorer-lines")
                .max_h(px(220.))
                .overflow_scroll()
                .children(
                    self.model
                        .explorer_output
                        .lines()
                        .filter(|line| line.to_lowercase().contains(&needle))
                        .map(|line| div().child(line.to_string())),
                ),
        );
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(blocks([
                selectors,
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(forward)
                    .child(favorites),
            ]))
            .child(service_view)
            .child(blocks([
                explorer,
                card("Troubleshooting", "Ferramentas para o Pod selecionado.")
                    .child(self.preset_buttons(presets::POD_TOOLS, cx))
                    .child(self.button("exec", "Bash no Pod", cx, |m| m.show_exec_hint())),
            ]))
    }
}

impl KubectlUtilApp {
    fn show_exec_hint(&mut self) {
        let namespace = self.namespace.trimmed();
        let pod = self.pod.trimmed();
        if namespace.is_empty() || pod.is_empty() {
            self.status = Status::warning("Selecione namespace e Pod.");
            return;
        }
        let context = self.context.trimmed();
        let flag = if context.is_empty() {
            String::new()
        } else {
            format!(" --context {context}")
        };
        self.status = "Bash interativo requer terminal externo; use o comando abaixo.".into();
        self.output_title = "Bash no Pod".into();
        self.output = format!(
            "kubectl exec -it{flag} -n {namespace} {pod} -- bash\n\nExecute em um terminal separado."
        );
    }
}
