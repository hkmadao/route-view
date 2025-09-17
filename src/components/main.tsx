import { Collapse, CollapseProps } from 'antd';
import React from 'react'
import Network from './Network';
import Route from './Route';

function MainModule() {
    const items: CollapseProps['items'] = [
        {
            key: 'network',
            label: '网络',
            children: <Network />,
        },
        {
            key: 'route',
            label: '静态路由',
            children: <Route />,
        },
    ];
    return (
        <>
            <Collapse items={items} defaultActiveKey={['network', 'route']} />
        </>
    )
}

export default MainModule