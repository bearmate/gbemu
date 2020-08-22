#pragma once
#include "App.xaml.g.h"

#include "GameBoy.h"

namespace winrt::gbemu::implementation
{
struct App : AppT<App>
{
  public:
    App();

    void OnLaunched(Windows::ApplicationModel::Activation::LaunchActivatedEventArgs const &);
    void OnSuspending(IInspectable const &, Windows::ApplicationModel::SuspendingEventArgs const &);
    void OnNavigationFailed(IInspectable const &, Windows::UI::Xaml::Navigation::NavigationFailedEventArgs const &);

    gbemu::DebuggerViewModel ViewModel();
    std::shared_ptr<gameboy::Gameboy> Gameboy();

  private:
    gbemu::DebuggerViewModel m_viewModel{nullptr};

    std::shared_ptr<DX::SwapChainRessources> m_scRessources{nullptr};
    std::shared_ptr<gameboy::Gameboy> m_gameboy{nullptr};
};
} // namespace winrt::gbemu::implementation
