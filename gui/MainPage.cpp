#include "pch.h"
#include "MainPage.h"
#include "MainPage.g.cpp"

#include "DebugPage.h"
#include "App.h"

using namespace winrt;
using namespace winrt::Windows::Foundation;
using namespace winrt::Windows::UI::Xaml;
using namespace winrt::Windows::UI::Core;
using namespace winrt::Windows::System::Threading;

namespace directx
{

com_ptr<ID2D1Factory1> CreateFactory()
{
    D2D1_FACTORY_OPTIONS options = {};

#ifdef _DEBUG
    options.debugLevel = D2D1_DEBUG_LEVEL_INFORMATION;
#else
    options.debugLevel = D2D1_DEBUG_LEVEL_NONE;
#endif

    com_ptr<ID2D1Factory1> factory;
    check_hresult(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, options, factory.put()));
    return factory;
}

com_ptr<ID3D11Device> CreateDevice()
{
    auto createDevice = [](D3D_DRIVER_TYPE const type, com_ptr<ID3D11Device> &device) {
        WINRT_ASSERT(!device);
        return D3D11CreateDevice(nullptr, type, nullptr, D3D11_CREATE_DEVICE_BGRA_SUPPORT, nullptr, 0,
                                 D3D11_SDK_VERSION, device.put(), nullptr, nullptr);
    };

    com_ptr<ID3D11Device> device;
    HRESULT hr = createDevice(D3D_DRIVER_TYPE_HARDWARE, device);

    if (hr == DXGI_ERROR_UNSUPPORTED)
    {
        hr = createDevice(D3D_DRIVER_TYPE_WARP, device);
    }

    check_hresult(hr);
    return device;
}

com_ptr<ID2D1DeviceContext> CreateRenderTarget(com_ptr<ID2D1Factory1> const &factory,
                                               com_ptr<ID3D11Device> const &device)
{
    WINRT_ASSERT(factory);
    WINRT_ASSERT(device);

    com_ptr<IDXGIDevice> const dxgiDevice = device.as<IDXGIDevice>();

    com_ptr<ID2D1Device> d2d1Device;
    check_hresult(factory->CreateDevice(dxgiDevice.get(), d2d1Device.put()));

    com_ptr<ID2D1DeviceContext> target;
    check_hresult(d2d1Device->CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE, target.put()));
    return target;
}

com_ptr<IDXGIFactory2> GetDxgiFactory(com_ptr<ID3D11Device> const &device)
{
    WINRT_ASSERT(device);

    com_ptr<IDXGIDevice> const dxgiDevice = device.as<IDXGIDevice>();

    com_ptr<IDXGIAdapter> adapter;
    check_hresult(dxgiDevice->GetAdapter(adapter.put()));

    com_ptr<IDXGIFactory2> factory;
    factory.capture(adapter, &IDXGIAdapter::GetParent);
    return factory;
}

void CreateDeviceSwapChainBitmap(com_ptr<IDXGISwapChain1> const &swapChain, com_ptr<ID2D1DeviceContext> const &target)
{
    WINRT_ASSERT(swapChain);
    WINRT_ASSERT(target);

    com_ptr<IDXGISurface> surface;
    surface.capture(swapChain, &IDXGISwapChain1::GetBuffer, 0);

    D2D1_BITMAP_PROPERTIES1 const props = {
        D2D1::BitmapProperties1(D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                                D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_IGNORE))};

    com_ptr<ID2D1Bitmap1> bitmap;
    check_hresult(target->CreateBitmapFromDxgiSurface(surface.get(), props, bitmap.put()));

    target->SetTarget(bitmap.get());
}

com_ptr<IDXGISwapChain1> CreateSwapChain(com_ptr<ID3D11Device> const &device)
{
    WINRT_ASSERT(device);

    com_ptr<IDXGIFactory2> const factory = GetDxgiFactory(device);

    DXGI_SWAP_CHAIN_DESC1 props = {};
    props.Width = 144;
    props.Height = 160;
    props.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    props.Stereo = false;
    props.SampleDesc.Count = 1;
    props.SampleDesc.Quality = 0;
    props.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    props.BufferCount = 2;
    props.Scaling = DXGI_SCALING_STRETCH;
    props.SwapEffect = DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
    props.Flags = 0;

    com_ptr<IDXGISwapChain1> swapChain;
    check_hresult(factory->CreateSwapChainForComposition(device.get(), &props, nullptr, swapChain.put()));
    return swapChain;
}

constexpr D2D1_COLOR_F COLOR_BLACK = {0.0f, 0.0f, 0.0f, 1.0f};
constexpr D2D1_COLOR_F COLOR_DARK = {0.33f, 0.33f, 0.33f, 1.0f};
constexpr D2D1_COLOR_F COLOR_LIGHT = {0.66f, 0.66f, 0.66f, 1.0f};
constexpr D2D1_COLOR_F COLOR_WHITE = {1.0f, 1.0f, 1.0f, 1.0f};

} // namespace directx

namespace winrt::gbemu::implementation
{

MainPage::MainPage()
{
    InitializeComponent();
    LoadContent();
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

void MainPage::LoadContent()
{
    m_factory = directx::CreateFactory();

    m_swapChainPanel = GbSwapChainPanel().as<ISwapChainPanelNative>();
    check_hresult(m_swapChainPanel->SetSwapChain(m_swapChain.get()));

    ThreadPool::RunAsync([=](IAsyncAction const &action) { RenderLoop(action); }, WorkItemPriority::High,
                         WorkItemOptions::TimeSliced);
}

void MainPage::RenderLoop(IAsyncAction const &)
{
    Render();

    m_renderLoopWorker = ThreadPool::RunAsync([=](IAsyncAction const &action) { RenderLoop(action); },
                                              WorkItemPriority::High, WorkItemOptions::TimeSliced);
}

void MainPage::Render()
{
    if (!m_target)
    {
        com_ptr<ID3D11Device> const device = directx::CreateDevice();
        m_target = directx::CreateRenderTarget(m_factory, device);
        m_swapChain = directx::CreateSwapChain(device);

        directx::CreateDeviceSwapChainBitmap(m_swapChain, m_target);
    }

    gameboy::Emulator &emulator = Application::Current().as<App>()->Emulator;
    // emulator.StepFrame();
    unsigned char const *frameBuffer = emulator.FrameBuffer();

    m_target->BeginDraw();
    Draw(frameBuffer);
    m_target->EndDraw();

    check_hresult(m_swapChain->Present(1, 0));
}

void MainPage::Draw(unsigned char const *frameBuffer)
{
    m_target->Clear(directx::COLOR_WHITE);
}

} // namespace winrt::gbemu::implementation
