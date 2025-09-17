import { FC, useEffect, useState } from 'react';
import { Provider } from 'react-redux';
import MainLayout from './main';
import store from './store';

const Component: FC<any> = () => {

  return (
    <>
      <Provider store={store}>
        <MainLayout />
      </Provider>
    </>
  );
};

export default Component;
