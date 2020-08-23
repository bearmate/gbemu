#include "pch.h"
#include "MainPage.h"
#include "MainPage.g.cpp"

#include "DebugPage.h"
#include "DebuggerViewModel.h"
#include "App.h"

using namespace winrt;
using namespace winrt::Windows::Foundation;
using namespace winrt::Windows::UI::Xaml;
using namespace winrt::Windows::UI::Core;
using namespace winrt::Windows::System::Threading;
using namespace winrt::Windows::Graphics::Display;
using namespace winrt::Windows::UI::Xaml::Controls;
using namespace winrt::Windows::ApplicationModel;

namespace winrt::gbemu::implementation
{

MainPage::MainPage()
{
    InitializeComponent();
    InitializeGameboy();

    RegisterEventHandler();
}

void MainPage::InitializeGameboy()
{
    m_gameboy = Application::Current().as<App>()->Gameboy();
    m_gameboy->SetDisplay(GbSwapChainPanel());
}

void MainPage::RegisterEventHandler()
{
    CoreWindow cw = Window::Current().CoreWindow();

    cw.VisibilityChanged(
        [=](CoreWindow const &cw, VisibilityChangedEventArgs const &args) { OnVisibilityChanged(cw, args); });

    cw.SizeChanged([=](CoreWindow const &cw, WindowSizeChangedEventArgs const &args) { OnSizeChanged(cw, args); });

    DisplayInformation di = DisplayInformation::GetForCurrentView();

    di.DpiChanged([=](DisplayInformation const &di, IInspectable const &args) { OnDpiChanged(di, args); });
    di.OrientationChanged(
        [=](DisplayInformation const &di, IInspectable const &args) { OnOrientationChanged(di, args); });
    DisplayInformation::DisplayContentsInvalidated(
        [=](DisplayInformation const &di, IInspectable const &args) { OnDisplayContentsInvalidated(di, args); });

    SwapChainPanel scp = GbSwapChainPanel();
    scp.CompositionScaleChanged(
        [=](const SwapChainPanel &scp, IInspectable const &args) { OnCompositionScaleChanged(scp, args); });
    scp.SizeChanged([=](const IInspectable &sender, SizeChangedEventArgs const &args) {
        OnSwapChainPanelSizeChanged(sender, args);
    });

    Application::Current().Suspending(
        [=](const IInspectable &sender, SuspendingEventArgs const &args) { OnSuspending(sender, args); });
}

gbemu::DebuggerViewModel MainPage::ViewModel()
{
    return Application::Current().as<gbemu::implementation::App>()->ViewModel();
}

void MainPage::BtOpenFile_Click(IInspectable const &, RoutedEventArgs const &)
{
    // TODO
}

void MainPage::BtDebug_Click(IInspectable const &, RoutedEventArgs const &)
{
    if (!MainSplit().IsPaneOpen())
    {
        DebugSidePanel().Navigate(xaml_typename<gbemu::DebugPage>());
        MainSplit().IsPaneOpen(true);
    }
    else
    {
        MainSplit().IsPaneOpen(false);
    }
}

void MainPage::BtSettings_Click(IInspectable const &, RoutedEventArgs const &)
{
    // TODO
}

void MainPage::BtPlay_Click(IInspectable const &sender, RoutedEventArgs const &e)
{
    auto app = Application::Current().as<gbemu::implementation::App>();
    std::shared_ptr<gameboy::Gameboy> gameboy = app->Gameboy();
    auto viewModel = app->ViewModel().as<gbemu::implementation::DebuggerViewModel>();

    gameboy->TogglePaused();
    if (gameboy->IsPaused())
    {
        BtPlay().Label(L"Play");
        BtStep().IsEnabled(true);
        viewModel->UpdateCpuRegisters(gameboy->GetEmulator());
        viewModel->UpdateDisassembly(gameboy->GetEmulator());
    }
    else
    {
        BtPlay().Label(L"Pause");
        BtStep().IsEnabled(false);
        viewModel->UpdateCpuRegisters();
        viewModel->UpdateDisassembly();
    }

    // TODO: this should happen automatically
    if (MainSplit().IsPaneOpen())
    {
        if (auto debugPage = DebugSidePanel().Content().try_as<gbemu::implementation::DebugPage>())
        {
            debugPage->Update();
        }
    }
}

void MainPage::BtStep_Click(IInspectable const &sender, RoutedEventArgs const &e)
{
    auto app = Application::Current().as<gbemu::implementation::App>();
    std::shared_ptr<gameboy::Gameboy> gameboy = app->Gameboy();
    auto viewModel = app->ViewModel().as<gbemu::implementation::DebuggerViewModel>();

    if (!gameboy->IsPaused())
    {
        return;
    }

    gameboy->Step();
    viewModel->UpdateCpuRegisters(gameboy->GetEmulator());
    viewModel->UpdateDisassembly(gameboy->GetEmulator());

    // TODO: this should happen automatically
    if (MainSplit().IsPaneOpen())
    {
        if (auto debugPage = DebugSidePanel().Content().try_as<gbemu::implementation::DebugPage>())
        {
            debugPage->Update();
        }
    }
}

void MainPage::OnVisibilityChanged(CoreWindow const &sender, VisibilityChangedEventArgs const &args)
{
    m_windowVisibile = args.Visible();
    if (m_windowVisibile)
    {
        StartRenderLoop();
    }
    else
    {
        StopRenderLoop();
    }
}

void MainPage::OnSizeChanged(CoreWindow const &sender, WindowSizeChangedEventArgs const &args)
{
    m_gameboy->SetSize(args.Size());
}

void MainPage::OnDpiChanged(DisplayInformation const &sender, IInspectable const &args)
{
    m_gameboy->SetDpi(sender.LogicalDpi());
}

void MainPage::OnOrientationChanged(DisplayInformation const &sender, IInspectable const &args)
{
    m_gameboy->SetOrientation(sender.CurrentOrientation());
}

void MainPage::OnDisplayContentsInvalidated(DisplayInformation const &sender, IInspectable const &args)
{
    m_gameboy->ValidateRessources();
}

void MainPage::OnCompositionScaleChanged(SwapChainPanel const &sender, IInspectable const &args)
{
    m_gameboy->SetCompositionScale(sender.CompositionScaleX(), sender.CompositionScaleY());
}

void MainPage::OnSwapChainPanelSizeChanged(IInspectable const &sender, SizeChangedEventArgs const &args)
{
    m_gameboy->SetSize(args.NewSize());
}

void MainPage::OnSuspending(IInspectable const &sender, SuspendingEventArgs const &args)
{
    m_gameboy->TrimRessources();
}

void MainPage::StartRenderLoop()
{
    if (m_renderLoopWorker && m_renderLoopWorker.Status() == AsyncStatus::Started)
    {
        return;
    }

    m_renderLoopWorker = ThreadPool::RunAsync([=](IAsyncAction const &action) { RenderLoop(action); },
                                              WorkItemPriority::High, WorkItemOptions::TimeSliced);
}

void MainPage::StopRenderLoop()
{
    m_renderLoopWorker.Cancel();
}

void MainPage::RenderLoop(IAsyncAction const &action)
{
    while (action.Status() == AsyncStatus::Started)
    {
        m_gameboy->RenderFrame();
    }
}

} // namespace winrt::gbemu::implementation
