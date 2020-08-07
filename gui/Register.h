#pragma once
#include "Register.g.h"

namespace winrt::gbemu::implementation
{
    struct Register : RegisterT<Register>
    {
        Register(hstring const& name, hstring const& value = L"???");

        hstring Name();
        void Name(hstring const& value);
        hstring Value();
        void Value(hstring const& value);
        winrt::event_token PropertyChanged(Windows::UI::Xaml::Data::PropertyChangedEventHandler const& handler);
        void PropertyChanged(winrt::event_token const& token) noexcept;

    private:
        hstring m_name;
        hstring m_value;

        event<Windows::UI::Xaml::Data::PropertyChangedEventHandler> m_propertyChanged;
    };
}
