#pragma once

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
    void InitializeSwapChainPanel();
};

} // namespace winrt::gbemu::implementation

namespace winrt::gbemu::factory_implementation
{

struct MainPage : MainPageT<MainPage, implementation::MainPage>
{
};

} // namespace winrt::gbemu::factory_implementation
