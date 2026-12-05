/* SIAAP Web Client — Offline-First Loket Kasir TU (IndexedDB + Auto-Sync + Struk Termal) */
(function () {
  const DB_NAME = 'siaap_web_client_v1';
  const DB_VER = 1;

  function openIdb() {
    return new Promise((resolve, reject) => {
      const req = indexedDB.open(DB_NAME, DB_VER);
      req.onupgradeneeded = (e) => {
        const db = e.target.result;
        if (!db.objectStoreNames.contains('kv')) db.createObjectStore('kv');
        if (!db.objectStoreNames.contains('outbox')) db.createObjectStore('outbox', { keyPath: 'idempotency_key' });
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }

  async function idbGet(key, fallback) {
    try {
      const db = await openIdb();
      return await new Promise((resolve) => {
        const tx = db.transaction('kv', 'readonly');
        const r = tx.objectStore('kv').get(key);
        r.onsuccess = () => resolve(r.result !== undefined ? r.result : fallback);
        r.onerror = () => resolve(fallback);
      });
    } catch (_) {
      return fallback;
    }
  }

  async function idbSet(key, val) {
    try {
      const db = await openIdb();
      await new Promise((resolve) => {
        const tx = db.transaction('kv', 'readwrite');
        tx.objectStore('kv').put(val, key);
        tx.oncomplete = () => resolve(true);
        tx.onerror = () => resolve(false);
      });
    } catch (_) {}
  }

  async function outboxAll() {
    try {
      const db = await openIdb();
      return await new Promise((resolve) => {
        const tx = db.transaction('outbox', 'readonly');
        const r = tx.objectStore('outbox').getAll();
        r.onsuccess = () => resolve(Array.isArray(r.result) ? r.result : []);
        r.onerror = () => resolve([]);
      });
    } catch (_) {
      return [];
    }
  }

  async function outboxPut(item) {
    const db = await openIdb();
    await new Promise((resolve, reject) => {
      const tx = db.transaction('outbox', 'readwrite');
      tx.objectStore('outbox').put(item);
      tx.oncomplete = () => resolve(true);
      tx.onerror = () => reject(tx.error);
    });
  }

  async function outboxDelete(key) {
    const db = await openIdb();
    await new Promise((resolve) => {
      const tx = db.transaction('outbox', 'readwrite');
      tx.objectStore('outbox').delete(key);
      tx.oncomplete = () => resolve(true);
      tx.onerror = () => resolve(false);
    });
  }

  function uuidv4() {
    if (window.crypto && window.crypto.randomUUID) return window.crypto.randomUUID();
    const b = new Uint8Array(16);
    if (window.crypto && window.crypto.getRandomValues) window.crypto.getRandomValues(b);
    else for (let i = 0; i < 16; i++) b[i] = Math.floor(Math.random() * 256);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    const h = Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');
    return h.slice(0, 8) + '-' + h.slice(8, 12) + '-' + h.slice(12, 16) + '-' + h.slice(16, 20) + '-' + h.slice(20);
  }

  async function hashOfflineCred(username, password) {
    const raw = username.trim().toLowerCase() + ':' + password + ':SIAAP_PWA_V1';
    if (window.crypto && window.crypto.subtle) {
      const buf = await window.crypto.subtle.digest('SHA-256', new TextEncoder().encode(raw));
      return Array.from(new Uint8Array(buf), (b) => b.toString(16).padStart(2, '0')).join('');
    }
    let h = 2166136261;
    for (let i = 0; i < raw.length; i++) {
      h ^= raw.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    return 'fnv-' + (h >>> 0).toString(16);
  }

  function nowIsoLocal() {
    const d = new Date();
    const pad = (n) => String(n).padStart(2, '0');
    return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate()) + ' ' +
      pad(d.getHours()) + ':' + pad(d.getMinutes()) + ':' + pad(d.getSeconds());
  }

  const BULAN_ID = ['Januari', 'Februari', 'Maret', 'April', 'Mei', 'Juni', 'Juli', 'Agustus', 'September', 'Oktober', 'November', 'Desember'];

  window.siaapKasirApp = function () {
    const cfgEl = document.getElementById('siaap-kasir-init');
    let initCfg = { basePath: '', operator: null };
    try {
      if (cfgEl) initCfg = JSON.parse(cfgEl.textContent || '{}');
    } catch (_) {}
    const basePath = initCfg.basePath || '';

    return {
      operator: initCfg.operator || null,
      bearerToken: localStorage.getItem('siaap_kasir_token') || '',
      deviceCode: localStorage.getItem('siaap_device_code') || 'WEB-KASIR-01',
      isOnline: navigator.onLine,
      syncing: false,
      pendingCount: 0,
      lastSyncText: 'Belum sinkron',
      menuOpen: false,
      installPromptEvent: null,

      // Login mandiri kasir
      loginUser: '',
      loginPass: '',
      loginErr: '',
      loginBusy: false,

      // Master & Transaksi Lokal
      siswaList: [],
      jenisList: [],
      metodeList: [],
      kelasList: [],
      tagihanList: [],

      // Filter & Pilihan Aktif
      searchQ: '',
      kelasFilter: '0',
      selectedSiswaId: 0,
      selectedTagihanUuid: '',

      // Form Bayar / Cicil
      nominalBayar: 0,
      uangDiterima: 0,
      metodeId: 1,
      ketBayar: '',
      flashMsg: '',
      flashErr: false,

      // Modal Buat Tagihan Baru
      modalBuatTagihan: false,
      newTagihanJenisId: '',
      newTagihanBulan: new Date().getMonth() + 1,
      newTagihanTahun: new Date().getFullYear(),
      newTagihanCatatan: '',

      // Modal Struk Siap Cetak
      receiptModal: false,
      receiptData: null,

      formatRupiah(v) {
        return 'Rp ' + Math.round(Number(v || 0)).toLocaleString('id-ID');
      },
      formatTanggal(raw) {
        const m = String(raw || '').match(/^(\d{4})-(\d{2})-(\d{2})(?:[ T](\d{2}):(\d{2}))?/);
        if (!m) return raw || '-';
        let s = parseInt(m[3], 10) + ' ' + BULAN_ID[parseInt(m[2], 10) - 1] + ' ' + m[1];
        if (m[4] !== undefined && (m[4] !== '00' || m[5] !== '00')) s += ', ' + m[4] + '.' + m[5];
        return s;
      },
      authHeaders() {
        const h = { 'Accept': 'application/json' };
        if (this.bearerToken) h['Authorization'] = 'Bearer ' + this.bearerToken;
        return h;
      },
      notify(msg, isErr) {
        this.flashMsg = msg;
        this.flashErr = !!isErr;
        setTimeout(() => {
          if (this.flashMsg === msg) this.flashMsg = '';
        }, 5000);
      },

      filteredSiswa() {
        const q = this.searchQ.trim().toLowerCase();
        const kf = Number(this.kelasFilter || 0);
        return this.siswaList.filter((s) => {
          if (kf > 0 && Number(s.kelas_id || 0) !== kf) return false;
          if (!q) return true;
          return String(s.nama_lengkap || '').toLowerCase().includes(q) ||
            String(s.nis || '').toLowerCase().includes(q);
        }).slice(0, 80);
      },
      selectedSiswa() {
        return this.siswaList.find((s) => Number(s.id) === Number(this.selectedSiswaId)) || null;
      },
      siswaTagihan(siswaId) {
        return this.tagihanList
          .filter((t) => Number(t.siswa_id) === Number(siswaId) && t.status !== 'VOID')
          .sort((a, b) => {
            const rank = (st) => (st === 'PARTIAL' ? 0 : st === 'UNPAID' ? 1 : 2);
            return rank(a.status) - rank(b.status);
          });
      },
      siswaTotalSisa(siswaId) {
        return this.siswaTagihan(siswaId).reduce((acc, t) => acc + Number(t.sisa_tagihan || 0), 0);
      },
      selectedTagihan() {
        return this.tagihanList.find((t) => t.uuid === this.selectedTagihanUuid) || null;
      },
      kembalian() {
        const u = Number(this.uangDiterima || 0);
        const n = Number(this.nominalBayar || 0);
        return u > n ? (u - n) : 0;
      },

      selectSiswa(s) {
        this.selectedSiswaId = s.id;
        const list = this.siswaTagihan(s.id);
        const unpaid = list.find((t) => t.status !== 'PAID');
        if (unpaid) this.selectTagihan(unpaid);
        else this.selectedTagihanUuid = list.length ? list[0].uuid : '';
      },
      selectTagihan(t) {
        this.selectedTagihanUuid = t.uuid;
        const sisa = Math.round(Number(t.sisa_tagihan || 0));
        this.nominalBayar = sisa;
        this.uangDiterima = sisa;
        this.ketBayar = '';
      },
      setPct(pct) {
        const t = this.selectedTagihan();
        if (!t) return;
        const sisa = Math.round(Number(t.sisa_tagihan || 0));
        if (!t.bisa_dicicil) {
          this.nominalBayar = sisa;
          this.uangDiterima = sisa;
          return;
        }
        const v = Math.max(1000, Math.min(sisa, Math.round((sisa * pct) / 100)));
        this.nominalBayar = v;
        this.uangDiterima = v;
      },

      async loadFromLocalCache() {
        const cachedOp = await idbGet('operator', null);
        if (!this.operator && cachedOp) this.operator = cachedOp;
        this.siswaList = await idbGet('siswa', []);
        this.jenisList = await idbGet('jenis_transaksi', []);
        this.metodeList = await idbGet('metode_pembayaran', [{ id: 1, nama_metode: 'Tunai' }]);
        this.kelasList = await idbGet('kelas', []);
        this.tagihanList = await idbGet('tagihan_siswa', []);
        this.lastSyncText = await idbGet('last_sync_text', 'Mode Cache Lokal');
        if (this.metodeList.length > 0) this.metodeId = this.metodeList[0].id;
        const q = await outboxAll();
        this.pendingCount = q.length;
      },

      async saveMasterToCache() {
        await idbSet('siswa', this.siswaList);
        await idbSet('jenis_transaksi', this.jenisList);
        await idbSet('metode_pembayaran', this.metodeList);
        await idbSet('kelas', this.kelasList);
        await idbSet('tagihan_siswa', this.tagihanList);
      },

      async submitKasirLogin() {
        this.loginErr = '';
        const uname = this.loginUser.trim().toLowerCase();
        const pwd = this.loginPass;
        if (!uname || !pwd) {
          this.loginErr = 'Username dan kata sandi wajib diisi.';
          return;
        }
        this.loginBusy = true;
        try {
          const res = await fetch(basePath + '/api/v1/auth/login', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', 'Accept': 'application/json' },
            body: JSON.stringify({ username: uname, password: pwd, device_name: this.deviceCode })
          });
          const data = await res.json();
          if (res.ok && data.status === 'success') {
            this.bearerToken = data.token || '';
            localStorage.setItem('siaap_kasir_token', this.bearerToken);
            this.operator = {
              id: data.user.id,
              username: data.user.username,
              nama_lengkap: data.user.nama_lengkap,
              role: data.user.role,
              role_label: data.user.role_label
            };
            await idbSet('operator', this.operator);
            const offlineUsers = await idbGet('offline_users', {});
            offlineUsers[uname] = {
              hash: await hashOfflineCred(uname, pwd),
              operator: this.operator
            };
            await idbSet('offline_users', offlineUsers);
            this.loginPass = '';
            this.isOnline = true;
            await this.syncNow();
            this.loginBusy = false;
            return;
          }
          this.loginErr = data.message || 'Username atau kata sandi salah.';
        } catch (_) {
          // Server mati lampu / putus jaringan -> coba verifikasi offline di IndexedDB!
          this.isOnline = false;
          const offlineUsers = await idbGet('offline_users', {});
          const entry = offlineUsers[uname];
          if (entry && entry.hash === await hashOfflineCred(uname, pwd)) {
            this.operator = entry.operator;
            await idbSet('operator', this.operator);
            this.loginPass = '';
            this.notify('Masuk dalam Mode Offline (data lokal siap dipakai).', false);
          } else {
            this.loginErr = 'Server offline & akun ini belum pernah login di perangkat ini.';
          }
        }
        this.loginBusy = false;
      },

      async logoutKasir() {
        localStorage.removeItem('siaap_kasir_token');
        this.bearerToken = '';
        this.operator = null;
        await idbSet('operator', null);
        try {
          await fetch(basePath + '/logout', { method: 'POST', credentials: 'same-origin' });
        } catch (_) {}
        window.location.href = basePath + '/login';
      },

      async syncNow() {
        if (!this.operator || this.syncing) return;
        this.syncing = true;
        try {
          // 1. Dorong seluruh antrean outbox lebih dulu secara berurutan (CREATE_TAGIHAN lalu BAYAR_CICILAN)
          const queue = (await outboxAll()).sort((a, b) => (a.seq || 0) - (b.seq || 0));
          if (queue.length > 0) {
            const pushRes = await fetch(basePath + '/api/v1/client/sync', {
              method: 'POST',
              credentials: 'same-origin',
              headers: Object.assign({ 'Content-Type': 'application/json' }, this.authHeaders()),
              body: JSON.stringify({ device_code: this.deviceCode, items: queue })
            });
            if (pushRes.ok) {
              const pData = await pushRes.json();
              for (const r of (pData.results || [])) {
                if (r.status === 'SYNCED' || r.status === 'DUPLICATE_IGNORED') {
                  await outboxDelete(r.idempotency_key);
                }
              }
            }
          }

          // 2. Tarik data master & tagihan terbaru dari server
          const bootRes = await fetch(basePath + '/api/v1/client/bootstrap', {
            credentials: 'same-origin',
            headers: this.authHeaders()
          });
          if (bootRes.ok) {
            const bData = await bootRes.json();
            if (bData.status === 'success') {
              this.isOnline = true;
              this.operator = bData.operator || this.operator;
              this.siswaList = bData.siswa || [];
              this.jenisList = bData.jenis_transaksi || [];
              this.metodeList = bData.metode_pembayaran || [];
              this.kelasList = bData.kelas || [];
              this.tagihanList = bData.tagihan_siswa || [];
              if (this.metodeList.length > 0 && !this.metodeList.some((m) => m.id === Number(this.metodeId))) {
                this.metodeId = this.metodeList[0].id;
              }
              this.lastSyncText = this.formatTanggal(nowIsoLocal());
              await idbSet('operator', this.operator);
              await idbSet('last_sync_text', this.lastSyncText);
              await this.saveMasterToCache();
            }
          } else if (bootRes.status === 401) {
            this.operator = null;
          }
        } catch (_) {
          this.isOnline = false;
        }
        this.pendingCount = (await outboxAll()).length;
        this.syncing = false;
      },

      async buatTagihanKasir() {
        const s = this.selectedSiswa();
        const j = this.jenisList.find((x) => Number(x.id) === Number(this.newTagihanJenisId));
        if (!s || !j) {
          this.notify('Pilih siswa dan jenis pembayaran terlebih dahulu.', true);
          return;
        }
        const bln = j.sifat_penagihan === 'BULANAN' ? Number(this.newTagihanBulan) : null;
        const thn = Number(this.newTagihanTahun) || new Date().getFullYear();

        if (bln) {
          const dup = this.tagihanList.some((t) =>
            Number(t.siswa_id) === Number(s.id) &&
            Number(t.jenis_transaksi_id) === Number(j.id) &&
            Number(t.periode_bulan) === bln &&
            Number(t.periode_tahun) === thn &&
            t.status !== 'VOID'
          );
          if (dup) {
            this.notify('Tagihan bulan tersebut untuk siswa ini sudah ada.', true);
            return;
          }
        }

        const nomAwal = Number(j.nominal_default || 0);
        const pot = (s.is_alumni_tk && Number(j.potongan_alumni_tk || 0) > 0)
          ? Math.min(nomAwal, Number(j.potongan_alumni_tk))
          : 0;
        const netto = Math.max(0, nomAwal - pot);
        const tUuid = uuidv4();
        const noTgh = 'TGH-' + tUuid.slice(0, 6).toUpperCase();
        const pLabel = bln ? (BULAN_ID[bln - 1] + ' ' + thn) : ('Tahun ' + thn);

        const localTagihan = {
          id: 0,
          uuid: tUuid,
          nomor_tagihan: noTgh,
          siswa_id: s.id,
          jenis_transaksi_id: j.id,
          jenis_nama: j.nama,
          periode_bulan: bln,
          periode_tahun: thn,
          periode_label: pLabel,
          nominal_awal: nomAwal,
          diskon_snapshot: pot,
          keterangan_diskon: pot > 0 ? 'Potongan Alumni TK' : '',
          nominal_netto: netto,
          total_terbayar: 0,
          sisa_tagihan: netto,
          bisa_dicicil: !!j.bisa_dicicil,
          status: netto <= 0 ? 'PAID' : 'UNPAID',
          riwayat: []
        };

        this.tagihanList.unshift(localTagihan);
        await idbSet('tagihan_siswa', this.tagihanList);

        await outboxPut({
          seq: Date.now(),
          idempotency_key: uuidv4(),
          action_type: 'CREATE_TAGIHAN',
          entity_uuid: tUuid,
          client_created_at: nowIsoLocal(),
          payload: {
            siswa_id: s.id,
            jenis_transaksi_id: j.id,
            nomor_tagihan: noTgh,
            periode_bulan: bln,
            periode_tahun: thn,
            catatan: this.newTagihanCatatan
          }
        });

        this.pendingCount = (await outboxAll()).length;
        this.modalBuatTagihan = false;
        this.newTagihanCatatan = '';
        this.selectTagihan(localTagihan);
        this.notify(
          pot > 0
            ? ('Tagihan dibuat (otomatis dipotong Alumni TK ' + this.formatRupiah(pot) + ').')
            : 'Tagihan berhasil dibuat.',
          false
        );
        this.syncNow();
      },

      async simpanBayarKasir() {
        const s = this.selectedSiswa();
        const t = this.selectedTagihan();
        if (!s || !t) {
          this.notify('Pilih siswa dan tagihan yang akan dibayar.', true);
          return;
        }
        const nom = Math.round(Number(this.nominalBayar || 0));
        const sisa = Math.round(Number(t.sisa_tagihan || 0));
        if (nom <= 0) {
          this.notify('Nominal pembayaran harus lebih dari Rp 0.', true);
          return;
        }
        if (nom > sisa) {
          this.notify('Nominal pembayaran melebihi sisa tagihan (' + this.formatRupiah(sisa) + ').', true);
          return;
        }
        if (!t.bisa_dicicil && nom < sisa) {
          this.notify('Jenis pembayaran ini harus dibayar lunas sekaligus.', true);
          return;
        }

        const pUuid = uuidv4();
        const idemKey = uuidv4();
        const tglIso = nowIsoLocal();
        const noKwt = 'KWT-' + tglIso.slice(0, 10).replace(/-/g, '') + '-' + pUuid.slice(0, 6).toUpperCase();
        const metodeObj = this.metodeList.find((m) => Number(m.id) === Number(this.metodeId)) || { id: 1, nama_metode: 'Tunai' };

        const terbayarBaru = Math.round(Number(t.total_terbayar || 0)) + nom;
        const sisaBaru = Math.max(0, sisa - nom);
        const isLunas = sisaBaru <= 0;

        t.total_terbayar = terbayarBaru;
        t.sisa_tagihan = sisaBaru;
        t.status = isLunas ? 'PAID' : 'PARTIAL';
        t.riwayat = t.riwayat || [];
        t.riwayat.push({
          uuid: pUuid,
          nomor_kuitansi: noKwt,
          tanggal_bayar: tglIso.slice(0, 16),
          nominal: nom,
          metode_nama: metodeObj.nama_metode,
          operator_name: this.operator ? this.operator.nama_lengkap : 'Petugas TU'
        });

        await idbSet('tagihan_siswa', this.tagihanList);

        await outboxPut({
          seq: Date.now(),
          idempotency_key: idemKey,
          action_type: 'BAYAR_CICILAN',
          entity_uuid: pUuid,
          client_created_at: tglIso,
          payload: {
            tagihan_uuid: t.uuid,
            tagihan_id: t.id || 0,
            nominal_bayar: nom,
            metode_bayar_id: Number(metodeObj.id),
            nomor_kuitansi: noKwt,
            keterangan: this.ketBayar
          }
        });

        this.pendingCount = (await outboxAll()).length;

        this.receiptData = {
          nomor_kuitansi: noKwt,
          tanggal: this.formatTanggal(tglIso),
          siswa_nama: s.nama_lengkap,
          siswa_nis: s.nis,
          kelas_nama: s.kelas_nama,
          is_alumni_tk: !!s.is_alumni_tk,
          jenis_nama: t.jenis_nama,
          periode_label: t.periode_label,
          nominal_awal: t.nominal_awal,
          diskon_snapshot: t.diskon_snapshot,
          nominal_netto: t.nominal_netto,
          nominal_bayar: nom,
          uang_diterima: Math.max(nom, Math.round(Number(this.uangDiterima || 0))),
          kembalian: this.kembalian(),
          sisa_tagihan: sisaBaru,
          status_label: isLunas ? 'LUNAS' : 'CICILAN',
          metode_nama: metodeObj.nama_metode,
          operator_name: this.operator ? this.operator.nama_lengkap : 'Petugas TU',
          keterangan: this.ketBayar
        };
        this.receiptModal = true;
        this.nominalBayar = sisaBaru;
        this.uangDiterima = sisaBaru;
        this.ketBayar = '';

        this.notify(
          isLunas ? ('Pembayaran LUNAS tercatat (' + noKwt + ').') : ('Cicilan tercatat (' + noKwt + ').'),
          false
        );
        this.syncNow();
      },

      openReprintReceipt(s, t, rw) {
        this.receiptData = {
          nomor_kuitansi: rw.nomor_kuitansi,
          tanggal: this.formatTanggal(rw.tanggal_bayar),
          siswa_nama: s.nama_lengkap,
          siswa_nis: s.nis,
          kelas_nama: s.kelas_nama,
          is_alumni_tk: !!s.is_alumni_tk,
          jenis_nama: t.jenis_nama,
          periode_label: t.periode_label,
          nominal_awal: t.nominal_awal,
          diskon_snapshot: t.diskon_snapshot,
          nominal_netto: t.nominal_netto,
          nominal_bayar: rw.nominal,
          uang_diterima: rw.nominal,
          kembalian: 0,
          sisa_tagihan: t.sisa_tagihan,
          status_label: t.status === 'PAID' ? 'LUNAS' : 'CICILAN',
          metode_nama: rw.metode_nama,
          operator_name: rw.operator_name,
          keterangan: ''
        };
        this.receiptModal = true;
      },

      printReceiptNow() {
        window.print();
      },

      async installPwa() {
        if (!this.installPromptEvent) return;
        this.installPromptEvent.prompt();
        await this.installPromptEvent.userChoice.catch(() => {});
        this.installPromptEvent = null;
      },

      async init() {
        if ('serviceWorker' in navigator) {
          navigator.serviceWorker.register((basePath || '') + '/sw.js').catch(() => {});
        }
        window.addEventListener('beforeinstallprompt', (e) => {
          e.preventDefault();
          this.installPromptEvent = e;
        });
        window.addEventListener('online', () => {
          this.isOnline = true;
          this.syncNow();
        });
        window.addEventListener('offline', () => {
          this.isOnline = false;
        });

        await this.loadFromLocalCache();
        if (this.operator) {
          await this.syncNow();
        }
        setInterval(() => {
          if (this.operator && navigator.onLine) this.syncNow();
        }, 15000);
      }
    };
  };
})();
