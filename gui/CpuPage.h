#pragma once

#include "CpuPage.g.h"

namespace winrt::gbemu::implementation
{
    struct CpuPage : CpuPageT<CpuPage>
    {
    public:
        CpuPage();

        gbemu::DebuggerViewModel CpuPage::ViewModel();

    private:
        gbemu::DebuggerViewModel m_viewModel{nullptr};
    };
}

namespace winrt::gbemu::factory_implementation
{
    struct CpuPage : CpuPageT<CpuPage, implementation::CpuPage>
    {
    };
}
