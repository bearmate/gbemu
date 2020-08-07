#include "pch.h"
#include "CpuPage.h"
#if __has_include("CpuPage.g.cpp")
#include "CpuPage.g.cpp"
#endif

#include "App.h"

using namespace winrt;
using namespace Windows::UI::Xaml;

namespace winrt::gbemu::implementation
{

CpuPage::CpuPage()
{
    InitializeComponent();
}

gbemu::DebuggerViewModel CpuPage::ViewModel()
{
    return Application::Current().as<gbemu::implementation::App>()->DebuggerViewModel;
}

} // namespace winrt::gbemu::implementation
