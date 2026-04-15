#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Env, String, Symbol, Vec, Address, token
};

// Struktur data ramalan
#[contracttype]
#[derive(Clone, Debug)]
pub struct Fortune {
    pub id: u64,
    pub name: String,
    pub message: String,
    pub luck: u32,
}

// Storage key
const FORTUNE_DATA: Symbol = symbol_short!("FORTUNE");

#[contract]
pub struct DukunOnline;

#[contractimpl]
impl DukunOnline {

    // 🔍 Ambil semua ramalan
    pub fn get_fortunes(env: Env) -> Vec<Fortune> {
        env.storage().instance().get(&FORTUNE_DATA).unwrap_or(Vec::new(&env))
    }

    // 💰 CREATE BERBAYAR
    pub fn create_fortune(
        env: Env,
        user: Address,
        token_address: Address,
        name: String,
        message: String
    ) -> String {

        // 🔐 wajib sign (Freighter)
        user.require_auth();

        // 💸 setup token client
        let token_client = token::Client::new(&env, &token_address);

        // 💰 fee (1 XLM)
        let fee: i128 = 1_0000000;

        // transfer dari user ke contract
        token_client.transfer(&user, &env.current_contract_address(), &fee);

        // logic lama
        let mut data: Vec<Fortune> =
            env.storage().instance().get(&FORTUNE_DATA).unwrap_or(Vec::new(&env));

        let luck = (env.prng().gen::<u64>() % 101) as u32;

        let fortune = Fortune {
            id: env.prng().gen::<u64>(),
            name,
            message,
            luck,
        };

        data.push_back(fortune);
        env.storage().instance().set(&FORTUNE_DATA, &data);

        String::from_str(&env, "Bayar berhasil, ramalan dibuat 🔮")
    }

    // 🎲 ROLL BERBAYAR
    pub fn roll_fortune(
        env: Env,
        user: Address,
        token_address: Address,
        name: String
    ) -> String {

        user.require_auth();

        let token_client = token::Client::new(&env, &token_address);

        // 💰 fee (0.5 XLM)
        let fee: i128 = 5000000;

        token_client.transfer(&user, &env.current_contract_address(), &fee);

        let mut data: Vec<Fortune> =
            env.storage().instance().get(&FORTUNE_DATA).unwrap_or(Vec::new(&env));

        let luck = (env.prng().gen::<u64>() % 101) as u32;

        let message = if luck > 80 {
            String::from_str(&env, "Hoki besar menanti kamu 💰")
        } else if luck > 50 {
            String::from_str(&env, "Hari yang cukup baik 🙂")
        } else if luck > 20 {
            String::from_str(&env, "Hati-hati hari ini ⚠️")
        } else {
            String::from_str(&env, "Mending tidur aja 😴")
        };

        let fortune = Fortune {
            id: env.prng().gen::<u64>(),
            name,
            message,
            luck,
        };

        data.push_back(fortune);
        env.storage().instance().set(&FORTUNE_DATA, &data);

        String::from_str(&env, "Gacha berhasil 🎲")
    }

    // ✏️ Update tetap gratis
    pub fn update_fortune(env: Env, id: u64, new_message: String) -> String {
        let mut data: Vec<Fortune> =
            env.storage().instance().get(&FORTUNE_DATA).unwrap_or(Vec::new(&env));

        for i in 0..data.len() {
            let mut f = data.get(i).unwrap();

            if f.id == id {
                f.message = new_message;
                data.set(i, f);

                env.storage().instance().set(&FORTUNE_DATA, &data);
                return String::from_str(&env, "Ramalan berhasil diupdate ✏️");
            }
        }

        String::from_str(&env, "Ramalan tidak ditemukan")
    }

    // ❌ Delete tetap gratis
    pub fn delete_fortune(env: Env, id: u64) -> String {
        let mut data: Vec<Fortune> =
            env.storage().instance().get(&FORTUNE_DATA).unwrap_or(Vec::new(&env));

        for i in 0..data.len() {
            if data.get(i).unwrap().id == id {
                data.remove(i);

                env.storage().instance().set(&FORTUNE_DATA, &data);
                return String::from_str(&env, "Ramalan dihapus 🗑️");
            }
        }

        String::from_str(&env, "Ramalan tidak ditemukan")
    }
}

mod test;