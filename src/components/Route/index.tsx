import { Button } from "antd";
import {
  ActionType,
  EditableProTable,
  ProColumns,
} from "@ant-design/pro-components";
import React, { useEffect, useRef, useState } from "react";
import { actionNew, TRoute } from "../modle";
import { useDispatch } from "react-redux";
import { useRouteData } from "../hooks";
import {
  addRoute,
  getRoute,
  removeAllRoute,
  removeRoute,
} from "../store/async-thunk";
import { actions } from "../store";

function Route() {
  const dispatch = useDispatch();
  const [editableKeys, setEditableRowKeys] = useState<React.Key[]>([]);
  const dataSource = useRouteData();
  const actionRef = useRef<ActionType>(null);

  useEffect(() => {
    handleRefresh();
  }, []);

  useEffect(() => {
    // @ts-ignore
    const newRoute = dataSource.findLast(
      (route: TRoute) => route.action === actionNew
    );
    if (newRoute) {
      // setEditableRowKeys([newRoute.id]);
      actionRef.current?.startEditable(newRoute.id);
    }
  }, [dataSource]);

  const handleRefresh = async () => {
    dispatch(getRoute());
  };

  const columns: ProColumns<TRoute>[] = [
    {
      width: 150,
      title: "网络地址",
      dataIndex: "dest",
      key: "dest",
      formItemProps: () => {
        return {
          rules: [{ required: true, message: "此项为必填项" }],
        };
      },
    },
    {
      width: 150,
      title: "掩码",
      key: "mask",
      dataIndex: "mask",
      formItemProps: () => {
        return {
          rules: [{ required: true, message: "此项为必填项" }],
        };
      },
    },
    {
      width: 150,
      title: "网关",
      key: "nextHop",
      dataIndex: "nextHop",
      formItemProps: () => {
        return {
          rules: [{ required: true, message: "此项为必填项" }],
        };
      },
    },
    {
      width: 100,
      title: "接口",
      dataIndex: "interfaceId",
      key: "interfaceId",
    },
    {
      width: 150,
      title: "协议",
      dataIndex: "proto",
      key: "proto",
      editable: false,
    },
    {
      width: 150,
      title: "Action",
      valueType: "option",
      render: (text, record, _, action) => [
        <a
          key="editable"
          style={{ display: record.action === 1 ? "block" : "none" }}
          onClick={() => {
            action?.startEditable?.(record.id);
          }}
        >
          编辑
        </a>,
        <a key="delete" onClick={handleRemove(record)}>
          删除
        </a>,
      ],
    },
  ];

  const handleAddRecord = () => {
    dispatch(actions.addRoute());
  };

  const handleRemove = (record: TRoute) => {
    return () => {
      dispatch(removeRoute(record));
    };
  };

  const handleRemoveAll = async () => {
    dispatch(removeAllRoute());
    handleRefresh();
  };

  const handleSave = async (
    rowKey: any,
    row: TRoute & {
      index?: number | undefined;
    },
    originRow: TRoute & {
      index?: number | undefined;
    }
  ) => {
    dispatch(addRoute(row));
  };

  return (
    <>
      <EditableProTable<TRoute>
        size={"small"}
        rowKey="id"
        headerTitle="ipv4手动管理路由"
        actionRef={actionRef}
        scroll={{
          x: 300,
          y: 300,
        }}
        recordCreatorProps={false}
        toolBarRender={() => [
          <Button onClick={handleAddRecord}>添加</Button>,
          <Button onClick={handleRemoveAll}>清空</Button>,
          <Button onClick={handleRefresh}>刷新</Button>,
        ]}
        loading={false}
        columns={columns}
        // request={async () => ({
        //     data: defaultData,
        //     total: 3,
        //     success: true,
        // })}
        value={dataSource}
        // onChange={setDataSource}
        editable={{
          type: "multiple",
          editableKeys,
          onSave: handleSave,
          onChange: setEditableRowKeys,
        }}
      />
    </>
  );
}

export default Route;
