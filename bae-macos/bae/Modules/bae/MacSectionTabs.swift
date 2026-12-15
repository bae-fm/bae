import BaeKit
import BaeKitViews
import Combine
import MacComponents
import MacServices
import SwiftUI

/// The title bar's Library and Import tabs: pills in a well, with the
/// selected section raised in it. A press that changes the section crossfades
/// the window.
struct MacSectionTabs: View {
    @CountsBody(MacSectionTabs.self)
    private var countsBody

    let selection: MainSection
    let onSelect: (MainSection) -> Void

    /// Sends each section switch the person makes on these tabs.
    @State
    private var switches = PassthroughSubject<Void, Never>()

    static let tabs: [TabStripTab<MainSection>] = [
        TabStripTab(tab: .library, name: String(localized: "Library")),
        TabStripTab(tab: .importing, name: String(localized: "Import")),
    ]

    var body: some View {
        TabStrip(
            tabs: Self.tabs,
            selection: selection,
            onSelect: { section in
                if section != selection { switches.send() }
                onSelect(section)
            },
            selectionFade: 0.15
        ) { model in
            SectionPills(model: model)
        }
        .background {
            WindowCrossfade(
                changes: switches.eraseToAnyPublisher(),
                duration: 0.2
            )
        }
        .countsLayout(countsBody)
    }
}

/// The pills' drawing: a well with the selected section raised in it.
private struct SectionPills: View {
    @CountsBody(SectionPills.self)
    private var countsBody

    let model: TabStripModel<MainSection>

    var body: some View {
        HStack(spacing: 0) {
            ForEach(model.tabs, id: \.tab) { entry in
                pill(entry.name, section: entry.tab)
            }
        }
        .padding(ThemeSpace.inline)
        .background(
            RoundedRectangle(cornerRadius: ThemeRadius.control)
                .fill(Theme.well)
        )
        .countsLayout(countsBody)
    }

    private func pill(_ title: String, section: MainSection) -> some View {
        let active = model.selection == section
        return Button {
            model.onSelect(section)
        } label: {
            Text(verbatim: title)
                .themeText(.strong)
                .foregroundStyle(
                    active ? Theme.textPrimary : Theme.textSecondary
                )
                .padding(.horizontal, ThemeSpace.edge)
                .padding(.vertical, ThemeSpace.compact)
                .background(
                    // Concentric with the well around it; the board's shadow
                    // is 0 1px 1.5px.
                    ShadowedFace(
                        cornerRadius: ThemeRadius.control - ThemeSpace.inline,
                        blur: 1.5,
                        offset: 1,
                        fill: AnyShapeStyle(Theme.tile)
                    )
                    .opacity(active ? 1 : 0)
                )
                .contentShape(Rectangle())
        }
        .buttonStyle(.accentPlain)
        .tabStripFrame(section, in: model)
    }
}
