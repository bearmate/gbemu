#pragma once

#include <d3d11.h>
#include <d2d1_1.h>
#include <dxgi1_2.h>
#include <windows.ui.xaml.media.dxinterop.h>

#include "MainPage.g.h"
#include "GameBoy.h"

namespace winrt::gbemu::implementation
{

struct MainPage : MainPageT<MainPage>
{
  public:
    MainPage();

    gbemu::DebuggerViewModel ViewModel();

    // TODO: rename
    void BtOpenFile_Click(winrt::Windows::Foundation::IInspectable const &sender,
                          winrt::Windows::UI::Xaml::RoutedEventArgs const &e);
    void BtDebug_Click(winrt::Windows::Foundation::IInspectable const &sender,
                       winrt::Windows::UI::Xaml::RoutedEventArgs const &e);
    void BtSettings_Click(winrt::Windows::Foundation::IInspectable const &sender,
                          winrt::Windows::UI::Xaml::RoutedEventArgs const &e);

    void OnVisibilityChanged(winrt::Windows::UI::Core::CoreWindow const &sender,
                             winrt::Windows::UI::Core::VisibilityChangedEventArgs const &args);
    void OnSizeChanged(winrt::Windows::UI::Core::CoreWindow const &sender,
                       winrt::Windows::UI::Core::WindowSizeChangedEventArgs const &args);

    void OnDpiChanged(winrt::Windows::Graphics::Display::DisplayInformation const &sender,
                      winrt::Windows::Foundation::IInspectable const &args);
    void OnOrientationChanged(winrt::Windows::Graphics::Display::DisplayInformation const &sender,
                              winrt::Windows::Foundation::IInspectable const &args);
    void OnDisplayContentsInvalidated(winrt::Windows::Graphics::Display::DisplayInformation const &sender,
                                      winrt::Windows::Foundation::IInspectable const &args);

    void OnCompositionScaleChanged(winrt::Windows::UI::Xaml::Controls::SwapChainPanel const &sender,
                                   winrt::Windows::Foundation::IInspectable const &args);
    void OnSwapChainPanelSizeChanged(winrt::Windows::Foundation::IInspectable const &sender,
                                     winrt::Windows::UI::Xaml::SizeChangedEventArgs const &args);
    void OnSuspending(winrt::Windows::Foundation::IInspectable const &sender,
                      winrt::Windows::ApplicationModel::SuspendingEventArgs const &args);

  private:
    void StartRenderLoop();
    void StopRenderLoop();

    void RenderLoop(winrt::Windows::Foundation::IAsyncAction const & action);

    void RegisterEventHandler();
    void InitializeGameboy();

    winrt::Windows::Foundation::IAsyncAction m_renderLoopWorker{nullptr};

    std::shared_ptr<gameboy::Gameboy> m_gameboy{nullptr};
    winrt::Windows::UI::Xaml::DispatcherTimer m_dispatcherTimer{nullptr};
    bool m_windowVisibile{true};

  public:
    void BtPlay_Click(winrt::Windows::Foundation::IInspectable const &sender,
                      winrt::Windows::UI::Xaml::RoutedEventArgs const &e);
    void BtStep_Click(winrt::Windows::Foundation::IInspectable const &sender,
                      winrt::Windows::UI::Xaml::RoutedEventArgs const &e);
};

} // namespace winrt::gbemu::implementation

namespace winrt::gbemu::factory_implementation
{

struct MainPage : MainPageT<MainPage, implementation::MainPage>
{
};

} // namespace winrt::gbemu::factory_implementation
