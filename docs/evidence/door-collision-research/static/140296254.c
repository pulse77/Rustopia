/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_140296254(longlong param_1,int param_2)

{
  undefined4 uVar1;
  int iVar2;
  uint uVar3;
  int iVar4;
  int iVar5;
  undefined8 uVar6;
  undefined8 *puVar7;
  undefined8 uVar8;
  undefined *puVar9;
  undefined1 auStack_b8 [32];
  void *local_98;
  undefined8 local_90;
  undefined1 local_88;
  undefined7 uStack_87;
  undefined8 local_78;
  ulonglong local_70;
  undefined1 local_68;
  undefined7 uStack_67;
  undefined8 local_58;
  ulonglong local_50;
  undefined8 local_48 [3];
  ulonglong local_30;
  undefined8 *local_28;
  
  local_90 = 0xfffffffffffffffe;
  local_28 = (undefined8 *)(DAT_1403fff60 ^ (ulonglong)auStack_b8);
  if (param_2 < 0x4d) {
    if (param_2 == 0x4c) {
      *(undefined1 *)(param_1 + 8) = 0x23;
      *(undefined4 *)(param_1 + 0x7c) = 0;
      puVar9 = &DAT_14036b300;
    }
    else {
      if (param_2 < 0x34) {
        if (param_2 != 0x33) {
          if (param_2 < 0x23) {
            if (param_2 == 0x22) {
              *(undefined2 *)(param_1 + 8) = 7;
              return local_28;
            }
            if (param_2 != 2) {
              if (param_2 == 3) {
                *(undefined1 *)(param_1 + 8) = 3;
                return local_28;
              }
              if (param_2 == 10) {
                *(undefined1 *)(param_1 + 8) = 2;
                return local_28;
              }
              if (param_2 != 0xd) {
                if (param_2 == 0xf) {
                  *(undefined1 *)(param_1 + 8) = 0x2a;
                  *(undefined1 *)(param_1 + 0x78) = 0;
                  *(undefined4 *)(param_1 + 0x100) = 0;
                  iVar2 = FUN_1402d3d58();
                  if (iVar2 % 100 == 0x4b) {
                    DAT_14050bdf4 = DAT_14050bdf4 + (float)(int)DAT_14050bdec;
                  }
                  *(undefined8 *)(param_1 + 0x104) = 0;
                  *(undefined8 *)(param_1 + 0x110) = 0;
                  *(undefined4 *)(param_1 + 0x10c) = 0;
                  *(undefined4 *)(param_1 + 0x118) = 0xffffffff;
                  uVar3 = (uint)DAT_14050bdf4;
                  DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + uVar3);
                  *(undefined4 *)(param_1 + 0x11c) = 0;
                  *(undefined8 *)(param_1 + 0x140) = 0;
                  return (undefined8 *)(ulonglong)uVar3;
                }
                if (param_2 == 0x13) {
                  *(undefined1 *)(param_1 + 8) = 4;
                  uVar6 = FUN_1400a2050();
                  uVar1 = FUN_1400077e8(uVar6);
                  puVar7 = (undefined8 *)FUN_140008a88(uVar1);
                  *(int *)(param_1 + 0x70) = (int)puVar7;
                  *(undefined4 *)(param_1 + 0x74) = 0;
                  *(undefined1 *)(param_1 + 0x78) = 3;
                  return puVar7;
                }
                if (param_2 != 0x1a) {
                  if (param_2 == 0x1e) {
                    *(undefined2 *)(param_1 + 8) = 0x205;
                    return local_28;
                  }
                  if (param_2 == 0x21) {
                    *(undefined1 *)(param_1 + 8) = 6;
                    return local_28;
                  }
                  return local_28;
                }
              }
            }
          }
          else {
            if (param_2 == 0x24) {
              *(undefined1 *)(param_1 + 8) = 8;
              *(undefined1 *)(param_1 + 0x78) = 0;
              return local_28;
            }
            if (param_2 == 0x26) {
              *(undefined1 *)(param_1 + 8) = 9;
              uVar6 = FUN_1400a2050();
              uVar1 = FUN_1400077e8(uVar6);
              puVar7 = (undefined8 *)FUN_140008a88(uVar1);
              *(int *)(param_1 + 0x70) = (int)puVar7;
              *(undefined4 *)(param_1 + 0x74) = 0;
              *(undefined8 *)(param_1 + 0x88) = 0;
              *(undefined8 *)(param_1 + 0x90) = 0;
              goto LAB_14029707f;
            }
            if (param_2 == 0x28) {
              *(undefined1 *)(param_1 + 8) = 10;
              *(undefined4 *)(param_1 + 0xc) = 0;
              *(undefined1 *)(param_1 + 0x78) = 0x7f;
              return local_28;
            }
            if (param_2 != 0x2b) {
              if (param_2 == 0x2e) {
                *(undefined1 *)(param_1 + 8) = 0xb;
                goto LAB_140296af8;
              }
              if (param_2 != 0x2f) {
                if (param_2 == 0x30) {
                  *(undefined1 *)(param_1 + 8) = 0xd;
                  return local_28;
                }
                if (param_2 == 0x31) {
                  local_98 = operator_new(0x30);
                  puVar7 = (undefined8 *)0x0;
                  if (local_98 != (void *)0x0) {
                    puVar7 = (undefined8 *)FUN_14025ca10(local_98);
                  }
                  *(undefined8 **)(param_1 + 0xb0) = puVar7;
                  *(undefined1 *)(param_1 + 8) = 0xe;
                  return puVar7;
                }
                if (param_2 == 0x32) {
                  *(undefined2 *)(param_1 + 8) = 0x807;
                  return local_28;
                }
                return local_28;
              }
              *(undefined1 *)(param_1 + 8) = 0xc;
              goto LAB_140296b39;
            }
          }
          *(undefined1 *)(param_1 + 8) = 1;
          return local_28;
        }
        *(undefined1 *)(param_1 + 8) = 0xf;
LAB_14029693d:
        *(undefined4 *)(param_1 + 0x74) = 0;
        return local_28;
      }
      if (0x3f < param_2) {
        if (param_2 == 0x41) {
          *(undefined1 *)(param_1 + 8) = 0x1a;
          uVar6 = FUN_1400a2050();
          uVar1 = FUN_1400077e8(uVar6);
          puVar7 = (undefined8 *)FUN_140008a88(uVar1);
          *(int *)(param_1 + 0x70) = (int)puVar7;
          *(undefined4 *)(param_1 + 0x74) = 0;
          *(undefined1 *)(param_1 + 9) = 0x18;
          return puVar7;
        }
        if (param_2 == 0x42) {
          *(undefined1 *)(param_1 + 8) = 0x1b;
        }
        else {
          if (param_2 == 0x43) {
            *(undefined1 *)(param_1 + 8) = 0x1c;
            uVar6 = FUN_1400a2050();
            uVar1 = FUN_1400077e8(uVar6);
            puVar7 = (undefined8 *)FUN_140008a88(uVar1);
            *(int *)(param_1 + 0x70) = (int)puVar7;
            *(undefined4 *)(param_1 + 0x74) = 0;
            *(undefined1 *)(param_1 + 9) = 0;
            *(undefined1 *)(param_1 + 0x78) = 0;
            return puVar7;
          }
          if (param_2 != 0x44) {
            if (param_2 == 0x47) {
              *(undefined1 *)(param_1 + 8) = 0x1e;
              *(undefined1 *)(param_1 + 0x78) = 0;
LAB_140296af8:
              *(undefined4 *)(param_1 + 0xc) = 0;
              return local_28;
            }
            if (param_2 == 0x48) {
              *(undefined1 *)(param_1 + 8) = 0x1f;
              local_98 = operator_new(0x10);
              *(void **)(param_1 + 0xc0) = local_98;
              uVar6 = FUN_140285ca0(local_48);
              uVar8 = FUN_140285ca0(&local_68);
              uVar6 = FUN_14006b57c(&local_88,uVar8,uVar6);
              FID_conflict_operator_(param_1 + 0x10,uVar6);
              if (0xf < local_70) {
                FUN_140004184(CONCAT71(uStack_87,local_88),local_70 + 1,1);
              }
              local_70 = 0xf;
              local_78 = 0;
              local_88 = 0;
              if (0xf < local_50) {
                FUN_140004184(CONCAT71(uStack_67,local_68),local_50 + 1,1);
              }
              local_50 = 0xf;
              local_58 = 0;
              local_68 = 0;
              if (0xf < local_30) {
                FUN_140004184(local_48[0],local_30 + 1,1);
              }
              *(undefined1 *)(param_1 + 9) = 0;
              uVar6 = FUN_1400a2050();
              uVar1 = FUN_1400077e8(uVar6);
              uVar1 = FUN_140008a88(uVar1);
              *(undefined4 *)(param_1 + 0x70) = uVar1;
              *(undefined4 *)(param_1 + 0x74) = 0;
              DAT_14050bdf0 = DAT_14050bdf0 + 1;
              *(undefined1 *)(param_1 + 0x78) = 0;
              *(undefined4 *)(param_1 + 0xc) = 0;
              *(undefined4 *)(param_1 + 0x7c) = 0;
              iVar2 = FUN_14008c444(0,0x100);
              iVar4 = FUN_14008c444(0,0x100);
              iVar5 = FUN_14008c444(0,0x100);
              *(int *)(*(longlong *)(param_1 + 0xc0) + 8) =
                   ((iVar2 * 0x100 + iVar4) * 0x100 + iVar5) * 0x100 + 0xff;
              **(undefined4 **)(param_1 + 0xc0) = 0x5460;
              *(undefined4 *)(*(longlong *)(param_1 + 0xc0) + 4) = 0x5460;
              puVar7 = *(undefined8 **)(param_1 + 0xc0);
              *(undefined4 *)((longlong)puVar7 + 0xc) = 0;
              return puVar7;
            }
            if (param_2 == 0x49) {
              *(undefined1 *)(param_1 + 8) = 0x20;
              DAT_14050bdf4 = DAT_14050bdf4 + 227339.0;
              goto LAB_140296b1b;
            }
            if (param_2 != 0x4a) {
              if (param_2 != 0x4b) {
                return local_28;
              }
              *(undefined1 *)(param_1 + 8) = 0x22;
              *(undefined4 *)(param_1 + 0x74) = 0;
              goto LAB_14029694d;
            }
            *(undefined1 *)(param_1 + 8) = 0x21;
            uVar6 = 2;
            puVar9 = &DAT_14036b304;
            goto LAB_140296c1b;
          }
          *(undefined1 *)(param_1 + 8) = 0x1d;
        }
        goto LAB_140296e4e;
      }
      if (param_2 == 0x3f) {
        *(undefined1 *)(param_1 + 8) = 0x19;
        return local_28;
      }
      if (param_2 == 0x34) {
        *(undefined1 *)(param_1 + 8) = 0x10;
        *(undefined1 *)(param_1 + 0x78) = 4;
        return local_28;
      }
      if (param_2 == 0x35) {
        *(undefined1 *)(param_1 + 8) = 0x11;
        return local_28;
      }
      if (param_2 == 0x36) {
        *(undefined2 *)(param_1 + 8) = 0x12;
        goto LAB_14029693d;
      }
      if (param_2 == 0x37) {
        local_98 = operator_new(0x30);
        uVar6 = 0;
        if (local_98 != (void *)0x0) {
          uVar6 = FUN_14025ca10(local_98);
        }
        *(undefined8 *)(param_1 + 0xb0) = uVar6;
        *(undefined1 *)(param_1 + 8) = 0x13;
        goto LAB_140296b39;
      }
      if (param_2 != 0x38) {
        if (param_2 == 0x39) {
          *(undefined1 *)(param_1 + 8) = 0x15;
          return local_28;
        }
        if (param_2 == 0x3b) {
          *(undefined1 *)(param_1 + 8) = 0x16;
          goto LAB_140296af8;
        }
        if (param_2 != 0x3d) {
          if (param_2 != 0x3e) {
            return local_28;
          }
          *(undefined1 *)(param_1 + 8) = 0x18;
          *(undefined8 *)(param_1 + 0x70) = 0;
          *(undefined4 *)(param_1 + 0xc) = 0;
LAB_14029694d:
          *(undefined4 *)(param_1 + 0x7c) = 0;
          return local_28;
        }
        *(undefined1 *)(param_1 + 8) = 0x17;
        *(undefined4 *)(param_1 + 0xc) = 0;
        goto LAB_140296b39;
      }
      *(undefined1 *)(param_1 + 8) = 0x14;
      puVar9 = &DAT_14036b303;
    }
    goto LAB_140296c18;
  }
  if (99 < param_2) {
    if (0x71 < param_2) {
      if (param_2 != 0x73) {
        if (param_2 == 0x74) {
          *(undefined1 *)(param_1 + 8) = 0x42;
          DAT_14050bdf0 = DAT_14050bdf0 + 1;
          return local_28;
        }
        if (param_2 == 0x75) {
          *(undefined1 *)(param_1 + 8) = 0x43;
        }
        else {
          if (param_2 != 0x76) {
            if (param_2 == 0x7b) {
              *(undefined1 *)(param_1 + 8) = 0x45;
              *(undefined8 *)(param_1 + 0x120) = 0;
              DAT_14050bdf4 = DAT_14050bdf4 + 88108.4;
            }
            else {
              if (param_2 != 0x7c) {
                if (param_2 == 0x7d) {
                  *(undefined1 *)(param_1 + 8) = 0x47;
                  *(undefined8 *)(param_1 + 0x120) = 0;
                  *(undefined4 *)(param_1 + 0x7c) = 0;
                  *(undefined4 *)(param_1 + 300) = 0;
                  puVar7 = operator_new(0xc);
                  *(undefined8 **)(param_1 + 0xd0) = puVar7;
                  *puVar7 = 0;
                  *(undefined2 *)(puVar7 + 1) = 1;
                  *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 9) = 0;
                  *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 8) = 1;
                  DAT_14050bdf0 = DAT_14050bdf0 + 1;
                  *(undefined4 *)(param_1 + 0xc) = 0;
                  iVar2 = FUN_1402d3d58();
                  puVar7 = (undefined8 *)((longlong)iVar2 * 0x51eb851f & 0xffffffff);
                  if (iVar2 % 100 == 9) {
                    puVar7 = (undefined8 *)(ulonglong)(uint)(int)DAT_14050bdec;
                    DAT_14050bdf4 = DAT_14050bdf4 + (float)(int)DAT_14050bdec;
                  }
                  *(undefined4 *)(param_1 + 0x128) = 0;
                  return puVar7;
                }
                if (param_2 == 0x7e) {
                  *(undefined1 *)(param_1 + 8) = 0x48;
                  *(undefined4 *)(param_1 + 0x134) = 1;
                  *(undefined4 *)(param_1 + 0x130) = 0;
                  *(undefined4 *)(param_1 + 0x138) = 0;
                  return local_28;
                }
                if (param_2 != 0x7f) {
                  return local_28;
                }
                *(undefined1 *)(param_1 + 8) = 0x49;
                goto LAB_14029694d;
              }
              *(undefined1 *)(param_1 + 8) = 0x46;
              *(undefined8 *)(param_1 + 0x120) = 0;
            }
            *(undefined4 *)(param_1 + 0x7c) = 0;
            *(undefined4 *)(param_1 + 300) = 0;
            return local_28;
          }
          *(undefined1 *)(param_1 + 8) = 0x44;
        }
        *(undefined4 *)(param_1 + 0x7c) = 0;
LAB_140296b1b:
        *(undefined8 **)(param_1 + 0xa0) = *(undefined8 **)(param_1 + 0x98);
        return *(undefined8 **)(param_1 + 0x98);
      }
      *(undefined1 *)(param_1 + 8) = 0x40;
      puVar7 = (undefined8 *)FUN_140004e60(param_1 + 0x30,&DAT_14036b302,0);
LAB_14029707f:
      *(undefined4 *)(param_1 + 0x7c) = 0;
      return puVar7;
    }
    if (param_2 == 0x71) {
      *(undefined1 *)(param_1 + 8) = 0x3f;
      if (DAT_14050bdf4 < 74.9167) {
        DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
      }
      uVar6 = FUN_1400a2050();
      uVar1 = FUN_1400077e8(uVar6);
      uVar1 = FUN_140008a88(uVar1);
      *(undefined4 *)(param_1 + 0x70) = uVar1;
      puVar7 = (undefined8 *)FUN_1402983b0(param_1 + 0xd8);
      *(undefined4 *)(param_1 + 0x7c) = 0;
      if (DAT_14050bdf4 < 48.7838) {
        DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
        return (undefined8 *)(ulonglong)(uint)(int)DAT_14050bdec;
      }
      return puVar7;
    }
    if (param_2 != 100) {
      if (param_2 != 0x65) {
        if (param_2 == 0x66) {
          *(undefined1 *)(param_1 + 8) = 0x3b;
          FUN_140004e60(param_1 + 0x30,&DAT_14036b2e9,0);
          FUN_140004e60(param_1 + 0x10,"The Tomb Robber",0xf);
          uVar3 = (uint)DAT_14050bdf4;
          DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + uVar3);
          *(undefined1 *)(param_1 + 9) = 0;
          return (undefined8 *)(ulonglong)uVar3;
        }
        if (param_2 == 0x67) {
          *(undefined1 *)(param_1 + 8) = 0x3c;
          *(undefined1 *)(param_1 + 0x80) = 0;
          return local_28;
        }
        if (param_2 == 0x68) {
          *(undefined1 *)(param_1 + 8) = 0x3c;
          *(undefined1 *)(param_1 + 0x80) = 1;
          return local_28;
        }
        if (param_2 == 0x69) {
          *(undefined1 *)(param_1 + 8) = 0x3c;
          *(undefined1 *)(param_1 + 0x80) = 2;
          return local_28;
        }
        if (param_2 == 0x6a) {
          *(undefined1 *)(param_1 + 8) = 0x3c;
          *(undefined1 *)(param_1 + 0x80) = 3;
          return local_28;
        }
        if (param_2 == 0x6d) {
          *(undefined1 *)(param_1 + 8) = 0x3d;
          uVar6 = FUN_1400a2050();
          uVar1 = FUN_1400077e8(uVar6);
          uVar1 = FUN_140008a88(uVar1);
          *(undefined4 *)(param_1 + 0x70) = uVar1;
          puVar7 = operator_new(0x28);
          *(undefined8 **)(param_1 + 200) = puVar7;
          puVar7[1] = 0;
          *(undefined2 *)(puVar7 + 2) = 0;
          *puVar7 = 0;
          *(undefined4 *)((longlong)puVar7 + 0x14) = 0;
          puVar7[3] = 1;
          *(undefined4 *)(puVar7 + 4) = 0;
          *(undefined1 *)((longlong)puVar7 + 0x24) = 0;
          DAT_14050bdf0 = DAT_14050bdf0 + 0x31;
          return puVar7;
        }
        if (param_2 != 0x6f) {
          return local_28;
        }
        *(undefined1 *)(param_1 + 8) = 0x3e;
        puVar7 = operator_new(0xc);
        *(undefined8 **)(param_1 + 0xd0) = puVar7;
        *puVar7 = 0;
        *(undefined2 *)(puVar7 + 1) = 1;
        *(undefined4 *)(param_1 + 0x7c) = 0;
        iVar2 = FUN_1402d3d58();
        if (iVar2 % 100 == 0x39) {
          DAT_14050bdf4 = DAT_14050bdf4 + (float)(int)DAT_14050bdec;
          return (undefined8 *)(ulonglong)(uint)(int)DAT_14050bdec;
        }
        return (undefined8 *)((longlong)iVar2 * 0x51eb851f & 0xffffffff);
      }
      *(undefined1 *)(param_1 + 8) = 0x3a;
      *(undefined1 *)(param_1 + 0x78) = 0;
      *(undefined4 *)(param_1 + 0x7c) = 0;
      FUN_140004e60(param_1 + 0x10,&DAT_14036b2ea,0);
      goto LAB_140296e2e;
    }
    *(undefined1 *)(param_1 + 8) = 0x39;
LAB_140296e4e:
    uVar6 = FUN_1400a2050();
    uVar1 = FUN_1400077e8(uVar6);
    puVar7 = (undefined8 *)FUN_140008a88(uVar1);
    *(int *)(param_1 + 0x70) = (int)puVar7;
LAB_140296e68:
    *(undefined4 *)(param_1 + 0x74) = 0;
    return puVar7;
  }
  if (param_2 == 99) {
    *(undefined1 *)(param_1 + 8) = 0x38;
    DAT_14050bdf0 = DAT_14050bdf0 + 1;
    FUN_140004e60(param_1 + 0x30,&DAT_14036b2eb,0);
    *(undefined4 *)(param_1 + 0x7c) = 0;
LAB_140296e2e:
    DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
    return (undefined8 *)(ulonglong)(uint)(int)DAT_14050bdf4;
  }
  if (param_2 < 0x57) {
    if (param_2 != 0x56) {
      if (param_2 == 0x4d) {
        *(undefined1 *)(param_1 + 8) = 0x24;
        puVar7 = (undefined8 *)FUN_140004e60(param_1 + 0x10,&DAT_14036b2ef,0);
        *(undefined4 *)(param_1 + 0x7c) = 0;
        *(undefined4 *)(param_1 + 0x70) = 0;
        DAT_14050bdf4 = DAT_14050bdf4 + 5.0;
        goto LAB_140296e68;
      }
      if (param_2 == 0x4e) {
        *(undefined1 *)(param_1 + 8) = 0x25;
        uVar6 = FUN_14026ef54();
        FUN_14026e2f4(uVar6,param_1);
        DAT_14050bdf0 = DAT_14050bdf0 + 1;
        uVar6 = FUN_1400a2050();
        uVar1 = FUN_1400077e8(uVar6);
        puVar7 = (undefined8 *)FUN_140008a88(uVar1);
        *(int *)(param_1 + 0x70) = (int)puVar7;
        DAT_14050bdf4 = DAT_14050bdf4 + 4835.95;
        goto LAB_140296e68;
      }
      if (param_2 == 0x4f) {
        *(undefined1 *)(param_1 + 8) = 0x26;
        goto LAB_140296e4e;
      }
      if (param_2 != 0x50) {
        if (param_2 == 0x51) {
          *(undefined1 *)(param_1 + 8) = 0x28;
          *(undefined4 *)(param_1 + 0x7c) = 0x4080ff00;
          return local_28;
        }
        if (param_2 == 0x52) {
          *(undefined1 *)(param_1 + 8) = 0x29;
          goto LAB_14029694d;
        }
        if (param_2 == 0x53) {
          *(undefined1 *)(param_1 + 8) = 0x2b;
          *(undefined4 *)(param_1 + 0xc) = 0;
          *(undefined4 *)(param_1 + 0x7c) = 0;
          *(undefined4 *)(param_1 + 0x70) = 0;
          DAT_14050bdf0 = DAT_14050bdf0 + 1;
          goto LAB_14029693d;
        }
        if (param_2 == 0x54) {
          *(undefined1 *)(param_1 + 8) = 0x2c;
          goto LAB_140296af8;
        }
        if (param_2 != 0x55) {
          return local_28;
        }
        *(undefined1 *)(param_1 + 8) = 0x2d;
        FUN_140004e60(param_1 + 0x10,&DAT_14036b2ee,0);
        puVar7 = (undefined8 *)(ulonglong)(uint)(int)DAT_14050bdf4;
        DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
        *(undefined8 *)(param_1 + 0x70) = 0;
        *(undefined4 *)(param_1 + 0xc) = 0;
        *(undefined1 *)(param_1 + 9) = 1;
        *(undefined1 *)(param_1 + 0x78) = 0;
        goto LAB_14029707f;
      }
      *(undefined1 *)(param_1 + 8) = 0x27;
LAB_140296b32:
      *(undefined4 *)(param_1 + 0x74) = 0;
LAB_140296b39:
      uVar6 = FUN_1400a2050();
      uVar1 = FUN_1400077e8(uVar6);
      puVar7 = (undefined8 *)FUN_140008a88(uVar1);
      *(int *)(param_1 + 0x70) = (int)puVar7;
      return puVar7;
    }
    *(undefined1 *)(param_1 + 8) = 0x21;
    puVar9 = &DAT_14036b301;
  }
  else {
    if (param_2 != 0x57) {
      if (param_2 == 0x58) {
        *(undefined1 *)(param_1 + 8) = 0x30;
        DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
        local_98 = operator_new(0x30);
        uVar6 = 0;
        if (local_98 != (void *)0x0) {
          uVar6 = FUN_14025ca10(local_98);
        }
        *(undefined8 *)(param_1 + 0xb0) = uVar6;
        puVar7 = (undefined8 *)FUN_140004e60(param_1 + 0x10,&DAT_14036b2ec,0);
        *(undefined8 *)(param_1 + 0x70) = 0;
        goto LAB_14029707f;
      }
      if (param_2 == 0x59) {
        *(undefined2 *)(param_1 + 8) = 0x31;
        *(undefined4 *)(param_1 + 0x7c) = 2;
        *(undefined4 *)(param_1 + 0xc) = 0x32;
        DAT_14050bdf4 = DAT_14050bdf4 + 254719.0;
        return local_28;
      }
      if (param_2 != 0x5b) {
        if (param_2 != 0x5c) {
          if (param_2 == 0x5d) {
            *(undefined2 *)(param_1 + 8) = 0x134;
            *(undefined1 *)(param_1 + 0x78) = 10;
            *(undefined4 *)(param_1 + 0x7c) = 100;
          }
          else {
            if (param_2 == 0x60) {
              *(undefined1 *)(param_1 + 8) = 0x35;
              *(undefined4 *)(param_1 + 0x7c) = 0;
              goto LAB_140296af8;
            }
            if (param_2 != 0x61) {
              if (param_2 == 0x62) {
                *(undefined1 *)(param_1 + 8) = 0x37;
                *(undefined4 *)(param_1 + 0x7c) = 0;
                DAT_14050bdf0 = DAT_14050bdf0 + 1;
                uVar6 = FUN_1400a2050();
                uVar1 = FUN_1400077e8(uVar6);
                uVar1 = FUN_140008a88(uVar1);
                *(undefined4 *)(param_1 + 0x70) = uVar1;
                *(undefined4 *)(param_1 + 0x74) = 0;
                *(undefined8 **)(param_1 + 0xa0) = *(undefined8 **)(param_1 + 0x98);
                DAT_14050bdf4 = DAT_14050bdf4 + 229119.0;
                *(undefined4 *)(param_1 + 0xc) = 0;
                return *(undefined8 **)(param_1 + 0x98);
              }
              return local_28;
            }
            *(undefined1 *)(param_1 + 8) = 0x36;
            DAT_14050bdf0 = DAT_14050bdf0 + 0x50;
            local_28 = (undefined8 *)(param_1 + 0x10);
            *(undefined8 *)(param_1 + 0x20) = 0;
            if (0xf < *(ulonglong *)(param_1 + 0x28)) {
              local_28 = (undefined8 *)*local_28;
            }
            *(undefined1 *)local_28 = 0;
          }
          *(undefined4 *)(param_1 + 0x70) = 0;
          return local_28;
        }
        *(undefined1 *)(param_1 + 8) = 0x33;
        goto LAB_140296b1b;
      }
      *(undefined1 *)(param_1 + 8) = 0x32;
      goto LAB_140296b32;
    }
    *(undefined1 *)(param_1 + 8) = 0x2f;
    *(undefined4 *)(param_1 + 0x7c) = 0;
    *(undefined1 *)(param_1 + 0x78) = 0;
    DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
    puVar9 = &DAT_14036b2ed;
  }
LAB_140296c18:
  uVar6 = 0;
LAB_140296c1b:
  puVar7 = (undefined8 *)FUN_140004e60(param_1 + 0x10,puVar9,uVar6);
  return puVar7;
}
