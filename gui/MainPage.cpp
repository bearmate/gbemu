#include "pch.h"
#include "MainPage.h"
#include "MainPage.g.cpp"

#include "DebugPage.h"

using namespace winrt;
using namespace winrt::Windows::Foundation;
using namespace winrt::Windows::UI::Xaml;

namespace winrt::gbemu::implementation
{
    MainPage::MainPage()
    {
        InitializeComponent();
    }

    void MainPage::BtOpenFile_Click(IInspectable const&, RoutedEventArgs const&) {
        // TODO
    }

    void MainPage::BtDebug_Click(IInspectable const&, RoutedEventArgs const&) {
        if (!mainSplit().IsPaneOpen()) {
            sidePanel().Navigate(xaml_typename<gbemu::DebugPage>());
            mainSplit().IsPaneOpen(true);
        }
        else
            mainSplit().IsPaneOpen(false);
    }

    void MainPage::BtSettings_Click(IInspectable const&, RoutedEventArgs const&) {
        // TODO
    }

}

