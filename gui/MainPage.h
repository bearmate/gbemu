#pragma once

#include <d3d11.h>
#include <d2d1_1.h>
#include <dxgi1_2.h>
#include <windows.ui.xaml.media.dxinterop.h>

#include "MainPage.g.h"

namespace winrt::gbemu::implementation
{

struct MainPage : MainPageT<MainPage>
{
  public:
    MainPage();

    void BtOpenFile_Click(winrt::Windows::Foundation::IInspectable const &sender,
                          winrt::Windows::UI::Xaml::RoutedEventArgs const &e);
    void BtDebug_Click(winrt::Windows::Foundation::IInspectable const &sender,
                       winrt::Windows::UI::Xaml::RoutedEventArgs const &e);
    void BtSettings_Click(winrt::Windows::Foundation::IInspectable const &sender,
                          winrt::Windows::UI::Xaml::RoutedEventArgs const &e);

  private:
    void LoadContent();
    void RenderLoop(winrt::Windows::Foundation::IAsyncAction const &action);
    void Render();
    void Draw(unsigned char const *frameBuffer);

    winrt::Windows::Foundation::IAsyncAction m_renderLoopWorker;

    com_ptr<ID2D1Factory1> m_factory;
    com_ptr<ID2D1DeviceContext> m_target;
    com_ptr<IDXGISwapChain1> m_swapChain;
    com_ptr<ID2D1SolidColorBrush> m_brush;

    com_ptr<ISwapChainPanelNative> m_swapChainPanel;
};

} // namespace winrt::gbemu::implementation

namespace winrt::gbemu::factory_implementation
{

struct MainPage : MainPageT<MainPage, implementation::MainPage>
{
};

} // namespace winrt::gbemu::factory_implementation
