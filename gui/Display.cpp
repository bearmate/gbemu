#include "pch.h"
#include "Display.h"

#include <windows.ui.xaml.media.dxinterop.h>

#include <algorithm>

using namespace winrt;
using namespace winrt::Windows::UI::Core;
using namespace winrt::Windows::UI::Xaml::Controls;
using namespace winrt::Windows::Graphics::Display;
using namespace winrt::Windows::Foundation;
using namespace winrt::Windows::System::Threading;
using namespace DX;

SwapChainRessources::SwapChainRessources()
{
    CreateFactories();
    CreateDevice();
}

void SwapChainRessources::SetSwapChainPanel(SwapChainPanel const &scp)
{
    auto const di = DisplayInformation::GetForCurrentView();

    m_scp = scp;
    m_logicalSize = Size{static_cast<float>(scp.ActualWidth()), static_cast<float>(scp.ActualHeight())};
    m_nativeOrientation = di.NativeOrientation();
    m_currentOrientation = di.CurrentOrientation();
    m_compositionScaleX = scp.CompositionScaleX();
    m_compositionScaleY = scp.CompositionScaleY();
    m_dpi = di.LogicalDpi();

    m_d2dContext->SetDpi(m_dpi, m_dpi);

    OnWindowChanged();
}

void SwapChainRessources::SetLogicalSize(Size const &size)
{
    if (m_logicalSize != size)
    {
        m_logicalSize = size;
        OnWindowChanged();
    }
}

void SwapChainRessources::SetOrientation(DisplayOrientations const orientation)
{
    if (m_currentOrientation != orientation)
    {
        m_currentOrientation = orientation;
        OnWindowChanged();
    }
}

void SwapChainRessources::SetDpi(float const dpi)
{
    if (m_dpi != dpi)
    {
        m_dpi = dpi;
        m_d2dContext->SetDpi(m_dpi, m_dpi);
        OnWindowChanged();
    }
}

void SwapChainRessources::SetCompositionScale(float const scaleX, float const scaleY)
{
    if (m_compositionScaleX != scaleX || m_compositionScaleY != scaleY)
    {
        m_compositionScaleX = scaleX;
        m_compositionScaleY = scaleY;
        OnWindowChanged();
    }
}

void SwapChainRessources::OnWindowChanged()
{
    WINRT_ASSERT(m_scp);

    // clear references to elements of the swap chain to allow for changes
    m_d2dContext->SetTarget(nullptr);
    m_target = nullptr;
    m_d3dContext->Flush();

    // calculate size of the swap chain render target
    m_outputSize.Width = max(m_logicalSize.Width * m_compositionScaleX, 1.0f);
    m_outputSize.Height = max(m_logicalSize.Height * m_compositionScaleY, 1.0f);

    // check if dimensions have to be swapped, because the display is rotated
    auto const displayRotation = CalculateCurrentDisplayRotation();
    bool const swapDimensions =
        displayRotation == DXGI_MODE_ROTATION_ROTATE90 || displayRotation == DXGI_MODE_ROTATION_ROTATE270;
    m_renderTargetSize.Width = swapDimensions ? m_outputSize.Height : m_outputSize.Width;
    m_renderTargetSize.Height = swapDimensions ? m_outputSize.Width : m_outputSize.Height;

    // update swap chain
    if (!m_swapChain)
    {
        CreateSwapChain();
    }
    else
    {
        UpdateSwapChain();
    }

    // set swap chain rotation and calculate a transform matrix according to the rotation
    check_hresult(m_swapChain->SetRotation(displayRotation));
    // m_orientationTransformMatrix = CalculateOrientationTransformMatrix(displayRotation);

    // transform swap chain according to composition scale
    DXGI_MATRIX_3X2_F inverseScaleMatrix = {0.0f};
    inverseScaleMatrix._11 = 1.0f / (m_compositionScaleX);
    inverseScaleMatrix._22 = 1.0f / (m_compositionScaleY);

    check_hresult(m_swapChain.as<IDXGISwapChain2>()->SetMatrixTransform(&inverseScaleMatrix));

    // create a bitmap associated with swap chain backbuffer
    com_ptr<IDXGISurface2> dxgiSurface;
    dxgiSurface.capture(m_swapChain, &IDXGISwapChain1::GetBuffer, 0);
    D2D1_BITMAP_PROPERTIES1 bitmapProperties = D2D1::BitmapProperties1(
        D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
        D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED), m_dpi, m_dpi);
    check_hresult(m_d2dContext->CreateBitmapFromDxgiSurface(dxgiSurface.get(), &bitmapProperties, m_target.put()));
    m_d2dContext->SetTarget(m_target.get());

    // this is reccomended for store apps. don't know if it needed here
    m_d2dContext->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
}

void SwapChainRessources::CreateSwapChain()
{
    // create the swap chain
    com_ptr<IDXGIAdapter> dxgiAdapter;
    m_d3dDevice.as<IDXGIDevice3>()->GetAdapter(dxgiAdapter.put());

    com_ptr<IDXGIFactory2> factory;
    factory.capture(dxgiAdapter, &IDXGIAdapter::GetParent);

    DXGI_SWAP_CHAIN_DESC1 scd = {0};
    scd.Width = lround(m_renderTargetSize.Width);
    scd.Height = lround(m_renderTargetSize.Height);
    scd.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    scd.Stereo = false;
    scd.SampleDesc.Count = 1;
    scd.SampleDesc.Quality = 0;
    scd.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    scd.BufferCount = 2;
    scd.SwapEffect = DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
    scd.Flags = DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT;
    scd.Scaling = DXGI_SCALING_STRETCH;
    scd.AlphaMode = DXGI_ALPHA_MODE_IGNORE;

    check_hresult(factory->CreateSwapChainForComposition(m_d3dDevice.get(), &scd, nullptr, m_swapChain.put()));

    // associate the swap chain to the swap chain panel (needs to happen in the UI thread)
    m_scp.Dispatcher().RunAsync(CoreDispatcherPriority::High, [this]() {
        check_hresult(m_scp.as<ISwapChainPanelNative>()->SetSwapChain(m_swapChain.get()));
    });

    // get waitable object for frame latency
    m_frameLatencyWaitable = m_swapChain.as<IDXGISwapChain2>()->GetFrameLatencyWaitableObject();
}

void SwapChainRessources::UpdateSwapChain()
{
    check_hresult(m_swapChain->ResizeBuffers(2, lround(m_renderTargetSize.Width), lround(m_renderTargetSize.Height),
                                             DXGI_FORMAT_B8G8R8A8_UNORM,
                                             DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT));
}

DXGI_MODE_ROTATION SwapChainRessources::CalculateCurrentDisplayRotation()
{
    DXGI_MODE_ROTATION rotation = DXGI_MODE_ROTATION_UNSPECIFIED;

    switch (m_nativeOrientation)
    {
    case DisplayOrientations::Landscape:
        switch (m_currentOrientation)
        {
        case DisplayOrientations::Landscape:
            rotation = DXGI_MODE_ROTATION_IDENTITY;
            break;

        case DisplayOrientations::Portrait:
            rotation = DXGI_MODE_ROTATION_ROTATE270;
            break;

        case DisplayOrientations::LandscapeFlipped:
            rotation = DXGI_MODE_ROTATION_ROTATE180;
            break;

        case DisplayOrientations::PortraitFlipped:
            rotation = DXGI_MODE_ROTATION_ROTATE90;
            break;
        }
        break;

    case DisplayOrientations::Portrait:
        switch (m_currentOrientation)
        {
        case DisplayOrientations::Landscape:
            rotation = DXGI_MODE_ROTATION_ROTATE90;
            break;

        case DisplayOrientations::Portrait:
            rotation = DXGI_MODE_ROTATION_IDENTITY;
            break;

        case DisplayOrientations::LandscapeFlipped:
            rotation = DXGI_MODE_ROTATION_ROTATE270;
            break;

        case DisplayOrientations::PortraitFlipped:
            rotation = DXGI_MODE_ROTATION_ROTATE180;
            break;
        }
        break;
    }

    return rotation;
}

void SwapChainRessources::TrimRessources()
{
    m_d3dDevice.as<IDXGIDevice3>()->Trim();
}

void SwapChainRessources::ValidateRessources()
{
    com_ptr<IDXGIAdapter> dxgiAdapter;
    check_hresult(m_d3dDevice.as<IDXGIDevice3>()->GetAdapter(dxgiAdapter.put()));

    com_ptr<IDXGIFactory2> prevFactory;
    prevFactory.capture(dxgiAdapter, &IDXGIAdapter::GetParent);

    com_ptr<IDXGIAdapter1> prevDefAdapter;
    check_hresult(prevFactory->EnumAdapters1(0, prevDefAdapter.put()));

    DXGI_ADAPTER_DESC prevAdapterDesc;
    check_hresult(prevDefAdapter->GetDesc(&prevAdapterDesc));

    com_ptr<IDXGIFactory2> currFactory;
    currFactory.capture(&CreateDXGIFactory1);

    com_ptr<IDXGIAdapter1> currDefAdapter;
    check_hresult(currFactory->EnumAdapters1(00, currDefAdapter.put()));

    DXGI_ADAPTER_DESC currAdapterDesc;
    check_hresult(currDefAdapter->GetDesc(&currAdapterDesc));

    if (prevAdapterDesc.AdapterLuid.LowPart != currAdapterDesc.AdapterLuid.LowPart ||
        prevAdapterDesc.AdapterLuid.HighPart != currAdapterDesc.AdapterLuid.HighPart
        || FAILED(m_d3dDevice->GetDeviceRemovedReason()))
    {
        // TODO: handle lost device
        winrt::throw_hresult(DXGI_ERROR_DEVICE_RESET);
    }
}

void SwapChainRessources::WaitOn()
{
    if (m_frameLatencyWaitable)
    {
        if (WaitForSingleObjectEx(m_frameLatencyWaitable, INFINITE, TRUE) == WAIT_FAILED)
        {
            winrt::throw_last_error();
        }
    }
}

void SwapChainRessources::Present()
{
    check_hresult(m_swapChain->Present(1, 0));
}

void SwapChainRessources::CreateFactories()
{
    D2D1_FACTORY_OPTIONS options;
    ZeroMemory(&options, sizeof(D2D1_FACTORY_OPTIONS));

#if defined(_DEBUG)
    options.debugLevel = D2D1_DEBUG_LEVEL_INFORMATION;
#endif

    check_hresult(
        D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, IID_ID2D1Factory2, &options, m_d2dFactory.put_void()));
}

void SwapChainRessources::CreateDevice()
{
    auto createDevice = [](D3D_DRIVER_TYPE driverType, ID3D11Device **device, ID3D11DeviceContext **context,
                           D3D_FEATURE_LEVEL *featureLevel) {
        static UINT const flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
        static D3D_FEATURE_LEVEL const featureLevels[] = {
            D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0,
            D3D_FEATURE_LEVEL_9_3,  D3D_FEATURE_LEVEL_9_2,  D3D_FEATURE_LEVEL_9_1};

        return D3D11CreateDevice(nullptr, driverType, nullptr, flags, featureLevels, ARRAYSIZE(featureLevels),
                                 D3D11_SDK_VERSION, device, featureLevel, context);
    };

    winrt::com_ptr<ID3D11Device> device;
    winrt::com_ptr<ID3D11DeviceContext> context;

    HRESULT hr = createDevice(D3D_DRIVER_TYPE_HARDWARE, device.put(), context.put(), &m_featureLevel);
    if (hr == DXGI_ERROR_UNSUPPORTED)
    {
        // fallback to software device
        hr = createDevice(D3D_DRIVER_TYPE_WARP, device.put(), context.put(), &m_featureLevel);
    }
    check_hresult(hr);

    device.as(m_d3dDevice);
    context.as(m_d3dContext);

    com_ptr<IDXGIDevice3> dxgiDevice;
    m_d3dDevice.as(dxgiDevice);

    check_hresult(m_d2dFactory->CreateDevice(dxgiDevice.get(), m_d2dDevice.put()));
    check_hresult(m_d2dDevice->CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE, m_d2dContext.put()));
}

com_ptr<ID2D1DeviceContext1> SwapChainRessources::GetDeviceContext()
{
    return m_d2dContext;
}

com_ptr<ID2D1Bitmap1> SwapChainRessources::GetTarget()
{
    return m_target;
}
