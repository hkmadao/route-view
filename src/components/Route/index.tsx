import { Button, Table } from "antd";
import {
  EditableProTable,
  ProColumns,
  ProFormRadio,
  nanoid,
} from "@ant-design/pro-components";
import React, { useEffect, useState } from "react";
import { TRoute, initRoutekData } from "../modle";
import { invoke } from "@tauri-apps/api";
import { useDispatch } from "react-redux";
import { useRouteData } from "../hooks";
import { getRoute } from "../store/async-thunk";

function Route() {
  const dispatch = useDispatch();
  const [editableKeys, setEditableRowKeys] = useState<React.Key[]>([]);
  const dataSource = useRouteData();
  console.log("routes", dataSource);

  useEffect(() => {
    handleRefresh();
  }, []);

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
    const routeNew: TRoute = {
      key: nanoid(),
      id: nanoid(),
      dest: "192.168.0.0",
      mask: "255.255.255.0",
      nextHop: "192.168.0.1",
      interfaceId: "1",
      proto: "3",
    };
    return routeNew;
  };

  const handleRemove = (record: TRoute) => {
    return async () => {
      const r = await invoke("remove_route", {
        deleteAll: false,
        dest: record.dest,
      });
      //   setDataSource(dataSource.filter((item) => item.id !== record.id));
    };
  };

  const handleRemoveAll = async () => {
    const r = await invoke("remove_route", { deleteAll: true, dest: "" });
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
    console.log(rowKey, row, originRow);
    const r = await invoke("add_route", { addTable: row });
  };

  return (
    <>
      <EditableProTable<TRoute>
        size={"small"}
        rowKey="id"
        headerTitle="ipv4手动管理路由"
        scroll={{
          x: 300,
          y: 300,
        }}
        recordCreatorProps={{
          position: "bottom",
          record: handleAddRecord,
        }}
        toolBarRender={() => [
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
