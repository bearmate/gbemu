#pragma once

#include <winrt/gbemu.h>

#include <d3d11_2.h>
#include <d2d1_2.h>

namespace DX
{

struct SwapChainRessources
{
  public:
    SwapChainRessources();

    void SetSwapChainPanel(winrt::Windows::UI::Xaml::Controls::SwapChainPanel const &scp);
    void SetLogicalSize(winrt::Windows::Foundation::Size const &size);
    void SetOrientation(winrt::Windows::Graphics::Display::DisplayOrientations const orientation);
    void SetDpi(float const dpi);
    void SetCompositionScale(float const scaleX, float const scaleY);

    void TrimRessources();
    void ValidateRessources();

    void WaitOn();
    void Present();

    winrt::com_ptr<ID2D1DeviceContext1> GetDeviceContext();
    winrt::com_ptr<ID2D1Bitmap1> GetTarget();

  private:
    void OnWindowChanged();

    void CreateFactories();
    void CreateDevice();

    void CreateSwapChain();
    void UpdateSwapChain();

    DXGI_MODE_ROTATION CalculateCurrentDisplayRotation();
    // D2D1::Matrix3x2F CalculateOrientationTransformMatrix(DXGI_MODE_ROTATION rotation);

    // enabled feature level
    D3D_FEATURE_LEVEL m_featureLevel;

    // 3D device ressources
    winrt::com_ptr<ID3D11Device2> m_d3dDevice;
    winrt::com_ptr<ID3D11DeviceContext2> m_d3dContext;

    // 2D device ressources
    winrt::com_ptr<ID2D1Factory2> m_d2dFactory;
    winrt::com_ptr<ID2D1Device1> m_d2dDevice;
    winrt::com_ptr<ID2D1DeviceContext1> m_d2dContext;

    // swap chain
    winrt::Windows::UI::Xaml::Controls::SwapChainPanel m_scp{nullptr};
    winrt::com_ptr<IDXGISwapChain1> m_swapChain;
    winrt::com_ptr<ID2D1Bitmap1> m_target;
    HANDLE m_frameLatencyWaitable{NULL};

    // logical size of swap chain panel
    winrt::Windows::Foundation::Size m_logicalSize{0.0, 0.0};
    // actual size of swap chain panel
    winrt::Windows::Foundation::Size m_outputSize{0.0, 0.0};
    // size of the render target for the swap chain
    winrt::Windows::Foundation::Size m_renderTargetSize{0.0, 0.0};

    // orientations of the display
    winrt::Windows::Graphics::Display::DisplayOrientations m_nativeOrientation{
        winrt::Windows::Graphics::Display::DisplayOrientations::None};
    winrt::Windows::Graphics::Display::DisplayOrientations m_currentOrientation{
        winrt::Windows::Graphics::Display::DisplayOrientations::None};

    // transform matrix for application of the swap chain rotation
    // D2D1::Matrix3x2F m_orientationTransformMatrix{0.0, 0.0, 0.0, 0.0, 0.0, 0.0};

    // composition scale of the display
    float m_compositionScaleX{0};
    float m_compositionScaleY{0};

    // dpi of the display
    float m_dpi{0};
};

} // namespace DX
