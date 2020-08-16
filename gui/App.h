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

    gbemu::DebuggerViewModel DebuggerViewModel{nullptr};
    gameboy::Emulator Emulator;
};
} // namespace winrt::gbemu::implementation
