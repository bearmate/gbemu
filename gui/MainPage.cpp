#include "pch.h"
#include "MainPage.h"
#include "MainPage.g.cpp"

#include <windows.ui.xaml.media.dxinterop.h>

#include "DebugPage.h"

using namespace winrt;
using namespace winrt::Windows::Foundation;
using namespace winrt::Windows::UI::Xaml;

namespace winrt::gbemu::implementation
{
    MainPage::MainPage()
    {
        InitializeComponent();
        InitializeSwapChainPanel();
    }

    void MainPage::InitializeSwapChainPanel() {
        // TODO
    }

    void MainPage::BtOpenFile_Click(IInspectable const&, RoutedEventArgs const&) {
        // TODO
    }

    void MainPage::BtDebug_Click(IInspectable const&, RoutedEventArgs const&) {
        if (!MainSplit().IsPaneOpen()) {
            DebugSidePanel().Navigate(xaml_typename<gbemu::DebugPage>());
            MainSplit().IsPaneOpen(true);
        }
        else {
            MainSplit().IsPaneOpen(false);
        }
    }

    void MainPage::BtSettings_Click(IInspectable const&, RoutedEventArgs const&) {
        // TODO
    }

}
