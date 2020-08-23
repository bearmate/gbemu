#include "pch.h"
#include "DebugPage.h"
#if __has_include("DebugPage.g.cpp")
#include "DebugPage.g.cpp"
#endif

#include "DebuggerViewModel.h"
#include "CpuPage.h"

#include "App.h"

using namespace winrt;
using namespace Microsoft::UI::Xaml;

namespace winrt::gbemu::implementation
{

DebugPage::DebugPage()
{
    InitializeComponent();
}

void DebugPage::DebugNavigation_SelectionChanged(Controls::NavigationView const &,
                                                 Controls::NavigationViewSelectionChangedEventArgs const &args)
{
    auto selected = args.SelectedItem().as<Controls::NavigationViewItem>();
    if (selected)
    {
        auto tag = unbox_value<hstring>(selected.Tag());
        if (tag == L"CpuPage")
        {
            UpdateDebugInformation();
            DebugDetailsPage().Navigate(xaml_typename<gbemu::CpuPage>());
        }
        else if (tag == L"GpuPage")
            DebugDetailsPage().Navigate(xaml_typename<gbemu::GpuPage>());
        else if (tag == L"ApuPage")
            DebugDetailsPage().Navigate(xaml_typename<gbemu::ApuPage>());
        else if (tag == L"MemPage")
            DebugDetailsPage().Navigate(xaml_typename<gbemu::MemPage>());
        else if (tag == L"CartridgePage")
            DebugDetailsPage().Navigate(xaml_typename<gbemu::CartridgePage>());
        else
            throw hresult_invalid_argument(L"Debug details page does not exist");
    }
}

void DebugPage::Update()
{
    if (auto cpuPage = DebugDetailsPage().Content().try_as<gbemu::implementation::CpuPage>())
    {
        cpuPage->Update();
    }
}

void DebugPage::UpdateDebugInformation()
{
    auto app = winrt::Windows::UI::Xaml::Application::Current().as<gbemu::implementation::App>();

    auto viewModel = app->ViewModel().as<DebuggerViewModel>();
    viewModel->UpdateCpuRegisters(app->Gameboy()->GetEmulator());
}

} // namespace winrt::gbemu::implementation
