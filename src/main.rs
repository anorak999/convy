use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Convy",
        options,
        Box::new(|_cc| Ok(Box::<MyApp>::default())),
    )
}

struct MyApp {
    from_unit: String,
    to_unit: String,
    input_value: String,
    output_value: String,
    selected_category: UnitCategory,
    currency_rates: std::collections::HashMap<String, f64>,
}

impl Default for MyApp {
    fn default() -> Self {
        let mut currency_rates = std::collections::HashMap::new();
        currency_rates.insert("USD".to_string(), 1.0);
        currency_rates.insert("EUR".to_string(), 0.85);
        currency_rates.insert("GBP".to_string(), 0.75);
        currency_rates.insert("JPY".to_string(), 110.0);
        currency_rates.insert("CAD".to_string(), 1.25);
        
        Self {
            from_unit: "Meters".to_string(),
            to_unit: "Feet".to_string(),
            input_value: "1.0".to_string(),
            output_value: "3.28084".to_string(),
            selected_category: UnitCategory::Length,
            currency_rates,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum UnitCategory {
    Length,
    Weight,
    Temperature,
    Currency,
}

impl UnitCategory {
    fn units(&self) -> Vec<&'static str> {
        match self {
            UnitCategory::Length => vec!["Meters", "Feet", "Inches", "Kilometers", "Miles"],
            UnitCategory::Weight => vec!["Kilograms", "Pounds", "Ounces", "Grams"],
            UnitCategory::Temperature => vec!["Celsius", "Fahrenheit", "Kelvin"],
            UnitCategory::Currency => vec!["USD", "EUR", "GBP", "JPY", "CAD"],
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Convy");
            
            // Category selection
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.selected_category, UnitCategory::Length, "Length");
                ui.selectable_value(&mut self.selected_category, UnitCategory::Weight, "Weight");
                ui.selectable_value(&mut self.selected_category, UnitCategory::Temperature, "Temperature");
                ui.selectable_value(&mut self.selected_category, UnitCategory::Currency, "Currency");
            });
            
            ui.separator();
            
            // Unit selection
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_source("from_unit")
                    .selected_text(&self.from_unit)
                    .show_ui(ui, |ui| {
                        for unit in self.selected_category.units() {
                            ui.selectable_value(&mut self.from_unit, unit.to_string(), unit);
                        }
                    });
                
                ui.label("to");
                
                egui::ComboBox::from_id_source("to_unit")
                    .selected_text(&self.to_unit)
                    .show_ui(ui, |ui| {
                        for unit in self.selected_category.units() {
                            ui.selectable_value(&mut self.to_unit, unit.to_string(), unit);
                        }
                    });
            });
            
            ui.separator();
            
            // Value input and conversion
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.input_value);
                
                if ui.button("Convert").clicked() {
                    self.convert();
                }
                
                if ui.button("Swap").clicked() {
                    std::mem::swap(&mut self.from_unit, &mut self.to_unit);
                    std::mem::swap(&mut self.input_value, &mut self.output_value);
                }
                
                if ui.button("Clear").clicked() {
                    self.input_value = String::new();
                    self.output_value = String::new();
                }
                
                ui.label("=");
                
                ui.text_edit_singleline(&mut self.output_value);
            });
        });
    }
}

impl MyApp {
    fn convert(&mut self) {
        let input: f64 = self.input_value.parse().unwrap_or(0.0);
        let result = match self.selected_category {
            UnitCategory::Length => self.convert_length(input),
            UnitCategory::Weight => self.convert_weight(input),
            UnitCategory::Temperature => self.convert_temperature(input),
            UnitCategory::Currency => self.convert_currency(input),
        };
        self.output_value = format!("{:.5}", result);
    }
    
    fn convert_length(&self, value: f64) -> f64 {
        // Convert to meters first
        let meters = match self.from_unit.as_str() {
            "Meters" => value,
            "Feet" => value * 0.3048,
            "Inches" => value * 0.0254,
            "Kilometers" => value * 1000.0,
            "Miles" => value * 1609.344,
            _ => value,
        };
        
        // Convert from meters to target unit
        match self.to_unit.as_str() {
            "Meters" => meters,
            "Feet" => meters / 0.3048,
            "Inches" => meters / 0.0254,
            "Kilometers" => meters / 1000.0,
            "Miles" => meters / 1609.344,
            _ => meters,
        }
    }
    
    fn convert_weight(&self, value: f64) -> f64 {
        // Convert to kilograms first
        let kilograms = match self.from_unit.as_str() {
            "Kilograms" => value,
            "Pounds" => value * 0.453592,
            "Ounces" => value * 0.0283495,
            "Grams" => value * 0.001,
            _ => value,
        };
        
        // Convert from kilograms to target unit
        match self.to_unit.as_str() {
            "Kilograms" => kilograms,
            "Pounds" => kilograms / 0.453592,
            "Ounces" => kilograms / 0.0283495,
            "Grams" => kilograms / 0.001,
            _ => kilograms,
        }
    }
    
    fn convert_temperature(&self, value: f64) -> f64 {
        // Convert to Celsius first
        let celsius = match self.from_unit.as_str() {
            "Celsius" => value,
            "Fahrenheit" => (value - 32.0) * 5.0 / 9.0,
            "Kelvin" => value - 273.15,
            _ => value,
        };
        
        // Convert from Celsius to target unit
        match self.to_unit.as_str() {
            "Celsius" => celsius,
            "Fahrenheit" => celsius * 9.0 / 5.0 + 32.0,
            "Kelvin" => celsius + 273.15,
            _ => celsius,
        }
    }
    
    fn convert_currency(&self, value: f64) -> f64 {
        // Convert to USD first
        let usd = match self.currency_rates.get(&self.from_unit) {
            Some(rate) => value / rate,
            None => value,
        };
        
        // Convert from USD to target currency
        match self.currency_rates.get(&self.to_unit) {
            Some(rate) => usd * rate,
            None => usd,
        }
    }
}