#include "pch.h"
#include "Register.h"
#include "Register.g.cpp"

namespace winrt::gbemu::implementation
{
    Register::Register(hstring const& name, hstring const& value) : m_name{name}, m_value{value}
    {
    }

    hstring Register::Name()
    {
        return m_name;
    }

    void Register::Name(hstring const& value)
    {
        if (m_name != value)
        {
            m_name = value;
            m_propertyChanged(*this, Windows::UI::Xaml::Data::PropertyChangedEventArgs{L"Name"});
        }
    }

    hstring Register::Value()
    {
        return m_value;
    }

    void Register::Value(hstring const& value)
    {
        if (m_value != value)
        {
            m_value = value;
            m_propertyChanged(*this, Windows::UI::Xaml::Data::PropertyChangedEventArgs{L"Value"});
        }
    }

    winrt::event_token Register::PropertyChanged(Windows::UI::Xaml::Data::PropertyChangedEventHandler const& handler)
    {
        return m_propertyChanged.add(handler);
    }

    void Register::PropertyChanged(winrt::event_token const& token) noexcept
    {
        m_propertyChanged.remove(token);
    }
}
